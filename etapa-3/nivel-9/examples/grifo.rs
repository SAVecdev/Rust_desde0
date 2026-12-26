use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(2);
    let inicio = Instant::now();
    let grifo = tokio::spawn(async move {
        for litro in 1..=6 {
            tx.send(litro).await.unwrap();
        }
        inicio.elapsed()
    });
    let mut bebidos = Vec::new();
    while let Some(litro) = rx.recv().await {
        sleep(Duration::from_millis(50)).await;
        bebidos.push(litro);
    }
    let tardanza = grifo.await.unwrap();
    println!("{bebidos:?}");
    println!(
        "¿El grifo ha ido al ritmo del vaso? {}",
        tardanza >= Duration::from_millis(140)
    );
}
