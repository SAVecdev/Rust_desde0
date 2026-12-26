use axum::Router;
use axum::extract::Path;
use axum::routing::get;
use tokio::net::TcpListener;

async fn portada() -> &'static str {
    "La biblioteca\n"
}

async fn doble(Path(n): Path<u32>) -> String {
    format!("{}\n", u64::from(n) * 2)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = Router::new()
        .route("/", get(portada))
        .route("/doble/{n}", get(doble));
    let puerta = TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", puerta.local_addr()?);
    tokio::spawn(async move { axum::serve(puerta, app).await });

    for ruta in ["/", "/doble/21", "/doble/abc", "/otra"] {
        let r = reqwest::get(format!("{base}{ruta}")).await?;
        println!("{ruta} → {} {:?}", r.status(), r.text().await?);
    }
    Ok(())
}
