use crate::datos::Hora;
use crate::modelo::{Ficha, Modelo, Prediccion};
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use explora::ESTACIONES;
use serde::Deserialize;
use std::sync::Arc;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pregunta {
    estacion: String,
    /// 0 es lunes y 6 es domingo.
    dia_semana: u32,
    hora: u32,
    grados: f64,
    lluvia: f64,
}

pub fn rutas(modelo: Arc<Modelo>) -> Router {
    Router::new()
        .route("/modelo", get(ficha))
        .route("/prediccion", get(prediccion))
        .with_state(modelo)
}

async fn ficha(State(m): State<Arc<Modelo>>) -> Json<Ficha> {
    Json(m.ficha.clone())
}

async fn prediccion(
    State(m): State<Arc<Modelo>>,
    Query(p): Query<Pregunta>,
) -> Result<Json<Prediccion>, (StatusCode, &'static str)> {
    let no = |por_que| Err((StatusCode::UNPROCESSABLE_ENTITY, por_que));
    let Some(estacion) = ESTACIONES.iter().position(|(n, _)| *n == p.estacion) else {
        return no("no conozco esa estación");
    };
    if p.dia_semana > 6 || p.hora > 23 {
        return no("dia_semana va de 0 a 6, y hora de 0 a 23");
    }
    if !(-60.0..=60.0).contains(&p.grados) || !(0.0..=500.0).contains(&p.lluvia) {
        return no("ese tiempo no es de este planeta");
    }
    let (dia, hora, grados, lluvia) = (p.dia_semana, p.hora, p.grados, p.lluvia);
    Ok(Json(m.predecir(&Hora {
        estacion,
        dia,
        hora,
        grados,
        lluvia,
        viajes: 0.0,
    })))
}
