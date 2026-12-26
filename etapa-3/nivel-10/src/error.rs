use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

/// Todo lo que puede ir mal, visto desde quien llama a la API.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("no existe")]
    NoEncontrado,
    #[error("{0}")]
    Invalido(String),
    #[error("hay que identificarse")]
    SinIdentificar,
    #[error("no tienes permiso")]
    SinPermiso,
    #[error("{0}")]
    Conflicto(&'static str),
    #[error("demasiadas peticiones, prueba en unos segundos")]
    Saturado,
    /// El motivo se apunta en el registro y no se enseña.
    #[error("error interno")]
    Interno(#[source] anyhow::Error),
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let estado = match &self {
            Self::NoEncontrado => StatusCode::NOT_FOUND,
            Self::Invalido(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::SinIdentificar => StatusCode::UNAUTHORIZED,
            Self::SinPermiso => StatusCode::FORBIDDEN,
            Self::Conflicto(_) => StatusCode::CONFLICT,
            Self::Saturado => StatusCode::SERVICE_UNAVAILABLE,
            Self::Interno(causa) => {
                tracing::error!(causa = format!("{causa:#}"), "error interno");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        (estado, Json(json!({ "error": self.to_string() }))).into_response()
    }
}

impl From<sqlx::Error> for Error {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => Self::NoEncontrado,
            sqlx::Error::PoolTimedOut => Self::Saturado,
            otro => Self::Interno(anyhow::Error::new(otro).context("base de datos")),
        }
    }
}

impl From<JsonRejection> for Error {
    fn from(e: JsonRejection) -> Self {
        Self::Invalido(e.body_text())
    }
}

impl From<QueryRejection> for Error {
    fn from(e: QueryRejection) -> Self {
        Self::Invalido(e.body_text())
    }
}

impl From<PathRejection> for Error {
    fn from(_: PathRejection) -> Self {
        Self::NoEncontrado
    }
}

/// ¿Ha fallado porque ya existía?
pub(crate) fn es_repetido(e: &sqlx::Error) -> bool {
    e.as_database_error()
        .is_some_and(sqlx::error::DatabaseError::is_unique_violation)
}
