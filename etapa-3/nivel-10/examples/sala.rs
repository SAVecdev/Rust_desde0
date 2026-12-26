use axum::Router;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use axum::routing::get;
use futures::{SinkExt, StreamExt};
use tokio::net::TcpListener;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;

type Sala = broadcast::Sender<String>;

async fn entrar(State(sala): State<Sala>, cambio: WebSocketUpgrade) -> Response {
    cambio
        .max_message_size(4 * 1024)
        .on_upgrade(move |conexion| conversar(conexion, sala))
}

async fn conversar(conexion: WebSocket, sala: Sala) {
    let (mut enviar, mut recibir) = conexion.split();
    let mut oido = sala.subscribe();
    loop {
        tokio::select! {
            de_la_sala = oido.recv() => match de_la_sala {
                Ok(texto) => {
                    if enviar.send(Message::text(texto)).await.is_err() {
                        break;
                    }
                }
                // Se ha quedado atrás: pierde lo viejo y sigue.
                Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => break,
            },
            de_la_persona = recibir.next() => match de_la_persona {
                Some(Ok(Message::Text(texto))) => {
                    let _ = sala.send(texto.to_string());
                }
                Some(Ok(Message::Close(_)) | Err(_)) | None => break,
                Some(Ok(_)) => {}
            },
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    use tokio_tungstenite::connect_async;
    use tokio_tungstenite::tungstenite::Message;

    let (sala, _) = broadcast::channel(32);
    let app = Router::new()
        .route("/sala", get(entrar))
        .with_state(sala.clone());
    let puerta = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("ws://{}/sala", puerta.local_addr()?);
    tokio::spawn(async move { axum::serve(puerta, app).await });

    let (mut ana, saludo) = connect_async(&url).await?;
    let (mut luis, _) = connect_async(&url).await?;
    println!("{}", saludo.status());
    while sala.receiver_count() < 2 {
        tokio::task::yield_now().await;
    }
    ana.send(Message::text("Ana: ¿hay alguien?")).await?;
    println!("Luis lee: {}", luis.next().await.unwrap()?);
    luis.send(Message::text("Luis: yo")).await?;
    ana.next().await; // su propio mensaje
    println!("Ana lee: {}", ana.next().await.unwrap()?);
    ana.close(None).await?;
    Ok(())
}
