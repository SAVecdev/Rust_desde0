use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::middleware::{Next, from_fn};
use axum::response::Response;
use axum::routing::get;
use tower::ServiceExt;

async fn capa_a(peticion: Request, sigue: Next) -> Response {
    println!("→ A");
    let respuesta = sigue.run(peticion).await;
    println!("← A");
    respuesta
}

async fn capa_b(peticion: Request, sigue: Next) -> Response {
    println!("  → B");
    let respuesta = sigue.run(peticion).await;
    println!("  ← B");
    respuesta
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route(
            "/",
            get(async || {
                println!("    manejador");
                "hola"
            }),
        )
        .layer(from_fn(capa_b))
        .layer(from_fn(capa_a));
    let peticion = Request::get("/").body(Body::empty()).unwrap();
    let _ = app.oneshot(peticion).await;
}
