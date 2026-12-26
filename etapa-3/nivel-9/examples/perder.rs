use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::{interval, sleep};

async fn leer_pareja(rx: &mut mpsc::Receiver<u32>) -> Option<(u32, u32)> {
    let a = rx.recv().await?;
    let b = rx.recv().await?;
    Some((a, b))
}

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(8);
    tokio::spawn(async move {
        for n in 1..=6 {
            tx.send(n).await.unwrap();
            sleep(Duration::from_millis(30)).await;
        }
    });

    let mut reloj = interval(Duration::from_millis(50));
    let mut vistos = Vec::new();
    loop {
        tokio::select! {
            pareja = leer_pareja(&mut rx) => match pareja {
                Some((a, b)) => vistos.extend([a, b]),
                None => break,
            },
            _ = reloj.tick() => {}
        }
    }
    println!("Han llegado {} de 6: {vistos:?}", vistos.len());
}
