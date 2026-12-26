use crate::error::es_repetido;
use crate::socios::Bibliotecario;
use crate::{Error, Estado};
use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};

const POR_PAGINA: i64 = 20;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Libro {
    id: i64,
    titulo: String,
    autor: String,
    ejemplares: i64,
    disponibles: i64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LibroNuevo {
    titulo: String,
    autor: String,
    ejemplares: u16,
}

#[derive(Debug, Deserialize)]
pub struct Filtro {
    #[serde(default)]
    buscar: String,
    /// Último número de la página anterior.
    #[serde(default)]
    despues: i64,
}

pub async fn lista(
    State(estado): State<Estado>,
    filtro: Result<Query<Filtro>, QueryRejection>,
) -> Result<Json<Vec<Libro>>, Error> {
    let Query(filtro) = filtro?;
    let libros = sqlx::query_as(
        "SELECT id, titulo, autor, ejemplares,
                ejemplares - (SELECT count(*) FROM prestamos
                              WHERE libro_id = libros.id AND devuelto IS NULL) AS disponibles
         FROM libros
         WHERE id > ? AND (instr(lower(titulo), lower(?)) > 0 OR instr(lower(autor), lower(?)) > 0)
         ORDER BY id
         LIMIT ?",
    )
    .bind(filtro.despues)
    .bind(&filtro.buscar)
    .bind(&filtro.buscar)
    .bind(POR_PAGINA)
    .fetch_all(&estado.base)
    .await?;
    Ok(Json(libros))
}

pub async fn ver(
    State(estado): State<Estado>,
    id: Result<Path<i64>, PathRejection>,
) -> Result<Json<Libro>, Error> {
    let Path(id) = id?;
    let libro = sqlx::query_as(
        "SELECT id, titulo, autor, ejemplares,
                ejemplares - (SELECT count(*) FROM prestamos
                              WHERE libro_id = libros.id AND devuelto IS NULL) AS disponibles
         FROM libros WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&estado.base)
    .await?;
    Ok(Json(libro))
}

pub async fn anadir(
    State(estado): State<Estado>,
    _: Bibliotecario,
    nuevo: Result<Json<LibroNuevo>, JsonRejection>,
) -> Result<impl IntoResponse, Error> {
    let Json(nuevo) = nuevo?;
    let titulo = texto("el título", &nuevo.titulo)?;
    let autor = texto("el autor", &nuevo.autor)?;
    if nuevo.ejemplares == 0 {
        return Err(Error::Invalido("hace falta al menos un ejemplar".into()));
    }
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO libros (titulo, autor, ejemplares) VALUES (?, ?, ?) RETURNING id",
    )
    .bind(titulo)
    .bind(autor)
    .bind(nuevo.ejemplares)
    .fetch_one(&estado.base)
    .await
    .map_err(|e| match es_repetido(&e) {
        true => Error::Conflicto("ese libro ya está en el catálogo"),
        false => e.into(),
    })?;
    let libro = Libro {
        id,
        titulo: titulo.to_string(),
        autor: autor.to_string(),
        ejemplares: nuevo.ejemplares.into(),
        disponibles: nuevo.ejemplares.into(),
    };
    let sitio = [(header::LOCATION, format!("/libros/{id}"))];
    Ok((StatusCode::CREATED, sitio, Json(libro)))
}

fn texto<'a>(que: &str, valor: &'a str) -> Result<&'a str, Error> {
    let limpio = valor.trim();
    match limpio.chars().count() {
        1..=200 => Ok(limpio),
        0 => Err(Error::Invalido(format!("falta {que}"))),
        _ => Err(Error::Invalido(format!("{que} es demasiado largo"))),
    }
}
