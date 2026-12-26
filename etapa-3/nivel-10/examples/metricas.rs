use axum::Router;
use axum::body::Body;
use axum::extract::{MatchedPath, Request, State};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::Response;
use axum::routing::get;
use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::{Arc, Mutex, PoisonError};
use tower::ServiceExt;

/// Cuántas peticiones hubo de cada (ruta, estado).
type Cuentas = Arc<Mutex<BTreeMap<(String, u16), u64>>>;

async fn contar(State(cuentas): State<Cuentas>, peticion: Request, sigue: Next) -> Response {
    // La ruta tal como se declaró: «/libros/{id}», y no «/libros/7».
    let ruta = peticion
        .extensions()
        .get::<MatchedPath>()
        .map_or("otra", MatchedPath::as_str)
        .to_string();
    let respuesta = sigue.run(peticion).await;
    let clave = (ruta, respuesta.status().as_u16());
    *cuentas
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .entry(clave)
        .or_default() += 1;
    respuesta
}

async fn metricas(State(cuentas): State<Cuentas>) -> String {
    let mut texto = String::from("# TYPE peticiones counter\n");
    for ((ruta, estado), n) in &*cuentas.lock().unwrap_or_else(PoisonError::into_inner) {
        let _ = writeln!(
            texto,
            "peticiones{{ruta=\"{ruta}\",estado=\"{estado}\"}} {n}"
        );
    }
    texto
}

#[tokio::main]
async fn main() {
    let cuentas = Cuentas::default();
    let app = Router::new()
        .route("/libros/{id}", get(async || "un libro"))
        .layer(from_fn_with_state(cuentas.clone(), contar))
        .with_state(cuentas.clone());
    for ruta in ["/libros/1", "/libros/2", "/libros/3", "/nada"] {
        let peticion = Request::get(ruta).body(Body::empty()).unwrap();
        let _ = app.clone().oneshot(peticion).await;
    }
    print!("{}", metricas(State(cuentas)).await);
}
