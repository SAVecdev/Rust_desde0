use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::ReceiverStream;

#[tokio::main]
async fn main() {
    let (tx, rx) = mpsc::channel(32);
    tokio::spawn(async move {
        for n in 1..=5 {
            tx.send(n).await.unwrap();
        }
        sleep(Duration::from_millis(80)).await;
        tx.send(6).await.unwrap();
    });

    let lotes = ReceiverStream::new(rx).chunks_timeout(3, Duration::from_millis(30));
    tokio::pin!(lotes);
    while let Some(lote) = lotes.next().await {
        println!("guardo de golpe {lote:?}");
    }
}
