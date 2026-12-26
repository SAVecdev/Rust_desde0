//! La puerta de entrada por HTTP.
use crate::cifras::PIXELES;
use crate::lotes::{Cola, Fallo};
use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Pregunta {
    pixeles: Vec<f32>,
}

#[derive(Serialize)]
struct Contestacion {
    cifra: usize,
    confianza: f32,
    /// Por debajo de cierta confianza es mejor que lo mire una persona.
    segura: bool,
}

pub fn rutas(cola: Cola) -> Router {
    Router::new()
        .route("/salud", get(|| async { "bien" }))
        .route("/clasificar", post(clasificar))
        .layer(DefaultBodyLimit::max(8 * 1024))
        .with_state(cola)
}

type Rechazo = (StatusCode, &'static str);

async fn clasificar(
    State(cola): State<Cola>,
    Json(p): Json<Pregunta>,
) -> Result<Json<Contestacion>, Rechazo> {
    if p.pixeles.len() != PIXELES {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, "hacen falta 144 valores"));
    }
    if !p.pixeles.iter().all(|v| (0.0..=1.0).contains(v)) {
        return Err((StatusCode::UNPROCESSABLE_ENTITY, "cada valor va de 0 a 1"));
    }
    let r = cola.pedir(p.pixeles).await.map_err(|f| match f {
        Fallo::Llena => (StatusCode::SERVICE_UNAVAILABLE, "hay demasiada cola"),
        Fallo::Rota => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "no se ha podido calcular",
        ),
    })?;
    let segura = r.confianza >= 0.8;
    Ok(Json(Contestacion {
        cifra: r.cifra,
        confianza: r.confianza,
        segura,
    }))
}
