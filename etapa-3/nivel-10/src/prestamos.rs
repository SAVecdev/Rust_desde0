use crate::avisos::Aviso;
use crate::base::ahora;
use crate::error::es_repetido;
use crate::socios::Sesion;
use crate::{Error, Estado};
use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};

const MAXIMO: i64 = 3;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Prestamo {
    id: i64,
    libro_id: i64,
    titulo: String,
    desde: i64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Peticion {
    libro_id: i64,
}

pub async fn mios(
    State(estado): State<Estado>,
    sesion: Sesion,
) -> Result<Json<Vec<Prestamo>>, Error> {
    let prestamos = sqlx::query_as(
        "SELECT prestamos.id, libro_id, titulo, desde
         FROM prestamos JOIN libros ON libros.id = libro_id
         WHERE socio_id = ? AND devuelto IS NULL
         ORDER BY prestamos.id",
    )
    .bind(sesion.socio_id)
    .fetch_all(&estado.base)
    .await?;
    Ok(Json(prestamos))
}

pub async fn prestar(
    State(estado): State<Estado>,
    sesion: Sesion,
    peticion: Result<Json<Peticion>, JsonRejection>,
) -> Result<impl IntoResponse, Error> {
    let Json(Peticion { libro_id }) = peticion?;

    // IMMEDIATE: reserva el turno de escritura antes de mirar nada.
    let mut tx = estado.base.begin_with("BEGIN IMMEDIATE").await?;
    let (titulo, disponibles): (String, i64) = sqlx::query_as(
        "SELECT titulo, ejemplares - (SELECT count(*) FROM prestamos
                                      WHERE libro_id = libros.id AND devuelto IS NULL)
         FROM libros WHERE id = ?",
    )
    .bind(libro_id)
    .fetch_one(&mut *tx)
    .await?;
    if disponibles <= 0 {
        return Err(Error::Conflicto("no quedan ejemplares"));
    }
    let ya_tiene: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM prestamos WHERE socio_id = ? AND devuelto IS NULL",
    )
    .bind(sesion.socio_id)
    .fetch_one(&mut *tx)
    .await?;
    if ya_tiene >= MAXIMO {
        return Err(Error::Conflicto("ya tienes tres libros"));
    }
    let desde = ahora();
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO prestamos (libro_id, socio_id, desde) VALUES (?, ?, ?) RETURNING id",
    )
    .bind(libro_id)
    .bind(sesion.socio_id)
    .bind(desde)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| match es_repetido(&e) {
        true => Error::Conflicto("ya tienes ese libro"),
        false => e.into(),
    })?;
    tx.commit().await?;

    let prestamo = Prestamo {
        id,
        libro_id,
        titulo,
        desde,
    };
    Ok((StatusCode::CREATED, Json(prestamo)))
}

pub async fn devolver(
    State(estado): State<Estado>,
    sesion: Sesion,
    id: Result<Path<i64>, PathRejection>,
) -> Result<StatusCode, Error> {
    let Path(id) = id?;
    let libro_id: i64 = sqlx::query_scalar(
        "UPDATE prestamos SET devuelto = ?
         WHERE id = ? AND socio_id = ? AND devuelto IS NULL
         RETURNING libro_id",
    )
    .bind(ahora())
    .bind(id)
    .bind(sesion.socio_id)
    .fetch_one(&estado.base)
    .await?;
    // Falla si nadie escucha, y no importa.
    let _ = estado.avisos.send(Aviso { libro_id });
    Ok(StatusCode::NO_CONTENT)
}
