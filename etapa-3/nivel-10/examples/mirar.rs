use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use std::time::Duration;
use tokio::net::TcpListener;

#[derive(Debug, Deserialize)]
struct Ficha {
    titulo: String,
    paginas: u32,
}

async fn pedir(cliente: &reqwest::Client, url: &str) -> Result<Ficha, reqwest::Error> {
    cliente
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = Router::new()
        .route(
            "/bien",
            get(async || Json(json!({ "titulo": "Niebla", "paginas": 280 }))),
        )
        .route(
            "/mal",
            get(async || (StatusCode::SERVICE_UNAVAILABLE, "ahora no")),
        )
        .route("/raro", get(async || Json(json!({ "titulo": "Niebla" }))))
        .route(
            "/lento",
            get(async || tokio::time::sleep(Duration::from_secs(60)).await),
        );
    let puerta = TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", puerta.local_addr()?);
    tokio::spawn(async move { axum::serve(puerta, app).await });

    let cliente = reqwest::Client::builder()
        .connect_timeout(Duration::from_millis(200))
        .timeout(Duration::from_millis(300))
        .build()?;
    for ruta in ["/bien", "/mal", "/raro", "/lento"] {
        match pedir(&cliente, &format!("{base}{ruta}")).await {
            Ok(f) => println!("{ruta}: {} ({})", f.titulo, f.paginas),
            Err(e) if e.is_timeout() => println!("{ruta}: ha tardado demasiado"),
            Err(e) if e.is_decode() => println!("{ruta}: ha contestado algo que no entiendo"),
            Err(e) => println!("{ruta}: {:?}", e.status()),
        }
    }
    Ok(())
}
