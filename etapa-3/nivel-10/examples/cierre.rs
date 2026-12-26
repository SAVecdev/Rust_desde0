use axum::Router;
use axum::routing::get;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

async fn lenta() -> &'static str {
    tokio::time::sleep(Duration::from_millis(300)).await;
    "prestado"
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let parar = CancellationToken::new();
    let puerta = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/", puerta.local_addr()?);
    let app = Router::new().route("/", get(lenta));
    let servidor = tokio::spawn(
        axum::serve(puerta, app)
            .with_graceful_shutdown(parar.clone().cancelled_owned())
            .into_future(),
    );

    let a_medias = tokio::spawn(reqwest::get(url.clone()));
    tokio::time::sleep(Duration::from_millis(100)).await;
    parar.cancel();
    println!("pedido el cierre");
    println!("la de antes: {}", a_medias.await??.text().await?);
    servidor.await??;
    let e = reqwest::get(url).await.unwrap_err();
    println!(
        "una nueva: {}",
        if e.is_connect() {
            "ya no hay nadie"
        } else {
            "otra cosa"
        }
    );
    Ok(())
}
