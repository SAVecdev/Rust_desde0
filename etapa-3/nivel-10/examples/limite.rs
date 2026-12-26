use axum::error_handling::HandleErrorLayer;
use axum::http::StatusCode;
use axum::routing::get;
use axum::{BoxError, Router};
use std::time::Duration;
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower::limit::GlobalConcurrencyLimitLayer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let trabajo = async || {
        tokio::time::sleep(Duration::from_millis(200)).await;
        "hecho"
    };
    let app = Router::new().route("/", get(trabajo)).layer(
        ServiceBuilder::new()
            .layer(HandleErrorLayer::new(async |_: BoxError| {
                (StatusCode::SERVICE_UNAVAILABLE, "estamos llenos")
            }))
            .load_shed()
            .layer(GlobalConcurrencyLimitLayer::new(3)),
    );
    let puerta = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/", puerta.local_addr()?);
    tokio::spawn(async move { axum::serve(puerta, app).await });

    let cliente = reqwest::Client::new();
    let todas = (0..8).map(|_| cliente.get(&url).send());
    let (mut bien, mut llenos) = (0, 0);
    for r in futures::future::join_all(todas).await {
        match r?.status() {
            StatusCode::OK => bien += 1,
            _ => llenos += 1,
        }
    }
    println!("{bien} atendidas, {llenos} rechazadas al momento");
    Ok(())
}
