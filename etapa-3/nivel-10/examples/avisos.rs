use axum::Router;
use axum::extract::State;
use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use axum::routing::get;
use futures::{Stream, StreamExt};
use std::convert::Infallible;
use tokio::net::TcpListener;
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;

type Avisos = broadcast::Sender<String>;

async fn escuchar(
    State(avisos): State<Avisos>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let flujo = BroadcastStream::new(avisos.subscribe())
        .filter_map(|aviso| async move { aviso.ok() })
        .map(|texto| Ok(Event::default().event("disponible").data(texto)));
    Sse::new(flujo).keep_alive(KeepAlive::default())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (avisos, _) = broadcast::channel(16);
    let app = Router::new()
        .route("/avisos", get(escuchar))
        .with_state(avisos.clone());
    let puerta = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/avisos", puerta.local_addr()?);
    tokio::spawn(async move { axum::serve(puerta, app).await });

    let mut respuesta = reqwest::get(&url).await?;
    println!("{:?}", respuesta.headers()["content-type"]);
    for titulo in ["Niebla", "Nada"] {
        avisos.send(titulo.to_string())?;
        let trozo = respuesta.chunk().await?.unwrap_or_default();
        println!("{:?}", String::from_utf8_lossy(&trozo));
    }
    Ok(())
}
