//! API de una biblioteca.
//!
//! [`aplicacion`] construye el servicio completo a partir de un [`Estado`].
//! No abre puertos ni lee la configuración: de eso se ocupa `main`.

mod avisos;
mod base;
pub mod config;
mod error;
mod libros;
mod prestamos;
mod salud;
mod socios;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use sqlx::SqlitePool;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Semaphore, broadcast};
use tokio_util::sync::CancellationToken;
use tower_http::ServiceBuilderExt;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::request_id::MakeRequestUuid;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

pub use base::abrir_base;
pub use error::Error;
pub use socios::{Papel, crear_socio};

/// Lo que comparten todas las peticiones. Clonarlo es barato.
#[derive(Clone)]
pub struct Estado {
    base: SqlitePool,
    avisos: broadcast::Sender<avisos::Aviso>,
    /// Cuántas contraseñas se comprueban a la vez.
    turnos_clave: Arc<Semaphore>,
    parar: CancellationToken,
}

impl Estado {
    /// `parar` corta las conexiones que no terminan solas, como los avisos.
    pub fn nuevo(base: SqlitePool, parar: CancellationToken) -> Self {
        Self {
            base,
            avisos: broadcast::channel(64).0,
            turnos_clave: Arc::new(Semaphore::new(4)),
            parar,
        }
    }
}

/// Todas las rutas con todas sus capas.
pub fn aplicacion(estado: Estado) -> Router {
    let capas = tower::ServiceBuilder::new()
        .set_x_request_id(MakeRequestUuid)
        .layer(TraceLayer::new_for_http().make_span_with(tramo))
        .propagate_x_request_id()
        .layer(CatchPanicLayer::new())
        .layer(TimeoutLayer::with_status_code(
            StatusCode::GATEWAY_TIMEOUT,
            Duration::from_secs(10),
        ))
        .layer(DefaultBodyLimit::max(16 * 1024));

    Router::new()
        .route("/salud", get(salud::vivo))
        .route("/listo", get(salud::listo))
        .route("/libros", get(libros::lista).post(libros::anadir))
        .route("/libros/{id}", get(libros::ver))
        .route("/socios", post(socios::registrar))
        .route("/sesiones", post(socios::entrar).delete(socios::salir))
        .route("/prestamos", get(prestamos::mios).post(prestamos::prestar))
        .route("/prestamos/{id}", delete(prestamos::devolver))
        .route("/avisos", get(avisos::escuchar))
        .fallback(|| async { Error::NoEncontrado })
        .layer(capas)
        .with_state(estado)
}

/// El tramo lleva la ruta sin la consulta y nunca las cabeceras.
fn tramo<B>(peticion: &axum::http::Request<B>) -> tracing::Span {
    let id = peticion
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("-");
    tracing::info_span!(
        "peticion",
        metodo = %peticion.method(),
        ruta = peticion.uri().path(),
        id
    )
}
