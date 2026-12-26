use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep;
use tokio_stream::wrappers::ReceiverStream;
use tokio_stream::{Stream, StreamExt};

fn termometro() -> impl Stream<Item = i32> {
    let (tx, rx) = mpsc::channel(4);
    tokio::spawn(async move {
        for decimas in [215, 216, 999, 218, 221, 230, 228] {
            sleep(Duration::from_millis(10)).await;
            if tx.send(decimas).await.is_err() {
                break;
            }
        }
    });
    ReceiverStream::new(rx)
}

#[tokio::main]
async fn main() {
    let mut altas = termometro()
        .filter(|d| *d < 500)
        .map(|d| f64::from(d) / 10.0)
        .filter(|grados| *grados >= 21.8);

    while let Some(grados) = altas.next().await {
        println!("{grados:.1} °C");
    }
}
