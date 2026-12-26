use crate::base::ahora;
use crate::error::es_repetido;
use crate::{Error, Estado};
use anyhow::anyhow;
use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequestParts, State};
use axum::http::request::Parts;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use std::sync::OnceLock;
use tokio::task::spawn_blocking;

const VIDA_SESION: i64 = 8 * 60 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum Papel {
    Socio,
    Bibliotecario,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credenciales {
    nombre: String,
    clave: String,
}

/// Apunta a un socio y devuelve su número.
///
/// # Errors
///
/// Falla si el nombre o la clave no cumplen las reglas, o si el nombre está cogido.
pub async fn crear_socio(
    base: &SqlitePool,
    nombre: &str,
    clave: String,
    papel: Papel,
) -> Result<i64, Error> {
    let nombre = nombre.trim();
    if !(3..=30).contains(&nombre.chars().count())
        || !nombre.chars().all(|c| c.is_alphanumeric() || c == '-')
    {
        return Err(Error::Invalido(
            "el nombre lleva de 3 a 30 letras, cifras o guiones".into(),
        ));
    }
    if !(12..=128).contains(&clave.chars().count()) {
        return Err(Error::Invalido(
            "la clave lleva de 12 a 128 caracteres".into(),
        ));
    }
    let huella = spawn_blocking(move || cifrar(&clave))
        .await
        .map_err(|e| Error::Interno(e.into()))??;
    sqlx::query_scalar("INSERT INTO socios (nombre, clave, papel) VALUES (?, ?, ?) RETURNING id")
        .bind(nombre)
        .bind(huella)
        .bind(papel)
        .fetch_one(base)
        .await
        .map_err(|e| match es_repetido(&e) {
            true => Error::Conflicto("ese nombre ya está cogido"),
            false => e.into(),
        })
}

pub async fn registrar(
    State(estado): State<Estado>,
    datos: Result<Json<Credenciales>, JsonRejection>,
) -> Result<impl IntoResponse, Error> {
    let Json(datos) = datos?;
    let _turno = estado
        .turnos_clave
        .try_acquire()
        .map_err(|_| Error::Saturado)?;
    let id = crear_socio(&estado.base, &datos.nombre, datos.clave, Papel::Socio).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn entrar(
    State(estado): State<Estado>,
    datos: Result<Json<Credenciales>, JsonRejection>,
) -> Result<impl IntoResponse, Error> {
    let Json(datos) = datos?;
    let _turno = estado
        .turnos_clave
        .try_acquire()
        .map_err(|_| Error::Saturado)?;

    let socio: Option<(i64, String)> =
        sqlx::query_as("SELECT id, clave FROM socios WHERE nombre = ?")
            .bind(datos.nombre.trim())
            .fetch_optional(&estado.base)
            .await?;
    let (id, huella) = socio.unzip();
    let vale = spawn_blocking(move || comprobar(&datos.clave, huella))
        .await
        .map_err(|e| Error::Interno(e.into()))??;
    let (Some(id), true) = (id, vale) else {
        return Err(Error::SinIdentificar);
    };

    let token = nuevo_token()?;
    sqlx::query("DELETE FROM sesiones WHERE caduca <= ?")
        .bind(ahora())
        .execute(&estado.base)
        .await?;
    sqlx::query("INSERT INTO sesiones (huella, socio_id, caduca) VALUES (?, ?, ?)")
        .bind(huella_de(&token))
        .bind(id)
        .bind(ahora() + VIDA_SESION)
        .execute(&estado.base)
        .await?;
    let cuerpo = serde_json::json!({ "token": token, "segundos": VIDA_SESION });
    Ok((StatusCode::CREATED, Json(cuerpo)))
}

pub async fn salir(State(estado): State<Estado>, sesion: Sesion) -> Result<StatusCode, Error> {
    sqlx::query("DELETE FROM sesiones WHERE huella = ?")
        .bind(sesion.huella)
        .execute(&estado.base)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Quien hace la petición. Pedirlo como argumento obliga a identificarse.
pub struct Sesion {
    pub socio_id: i64,
    papel: Papel,
    huella: Vec<u8>,
}

impl FromRequestParts<Estado> for Sesion {
    type Rejection = Error;

    async fn from_request_parts(partes: &mut Parts, estado: &Estado) -> Result<Self, Error> {
        let token = partes
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(Error::SinIdentificar)?;
        let huella = huella_de(token);
        let (socio_id, papel) = sqlx::query_as(
            "SELECT socios.id, socios.papel
             FROM sesiones JOIN socios ON socios.id = sesiones.socio_id
             WHERE sesiones.huella = ? AND sesiones.caduca > ?",
        )
        .bind(&huella)
        .bind(ahora())
        .fetch_optional(&estado.base)
        .await?
        .ok_or(Error::SinIdentificar)?;
        Ok(Self {
            socio_id,
            papel,
            huella,
        })
    }
}

/// Como [`Sesion`], y además exige ser bibliotecario.
pub struct Bibliotecario;

impl FromRequestParts<Estado> for Bibliotecario {
    type Rejection = Error;

    async fn from_request_parts(partes: &mut Parts, estado: &Estado) -> Result<Self, Error> {
        let sesion = Sesion::from_request_parts(partes, estado).await?;
        match sesion.papel {
            Papel::Bibliotecario => Ok(Self),
            Papel::Socio => Err(Error::SinPermiso),
        }
    }
}

fn cifrar(clave: &str) -> Result<String, Error> {
    Argon2::default()
        .hash_password(clave.as_bytes())
        .map(|h| h.to_string())
        .map_err(|e| Error::Interno(anyhow!("cifrar: {e}")))
}

/// Tarda lo mismo exista o no el socio, para no revelar qué nombres existen.
fn comprobar(clave: &str, huella: Option<String>) -> Result<bool, Error> {
    static DE_RELLENO: OnceLock<String> = OnceLock::new();
    let existe = huella.is_some();
    let huella = huella.unwrap_or_else(|| {
        DE_RELLENO
            .get_or_init(|| cifrar("nadie usa esta clave").unwrap_or_default())
            .clone()
    });
    let huella =
        PasswordHash::new(&huella).map_err(|e| Error::Interno(anyhow!("huella guardada: {e}")))?;
    let vale = Argon2::default()
        .verify_password(clave.as_bytes(), &huella)
        .is_ok();
    Ok(vale && existe)
}

/// 32 bytes al azar, en hexadecimal.
fn nuevo_token() -> Result<String, Error> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| Error::Interno(anyhow!("azar: {e}")))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn huella_de(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}
