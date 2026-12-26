use crate::{Error, Estado};
use axum::extract::State;

/// El proceso responde. No mira nada más.
pub async fn vivo() -> &'static str {
    "bien"
}

/// Puede atender peticiones: la base de datos contesta.
pub async fn listo(State(estado): State<Estado>) -> Result<&'static str, Error> {
    sqlx::query("SELECT 1").execute(&estado.base).await?;
    Ok("listo")
}
