use futures::stream::{self, StreamExt};
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn descargar(numero: u64) -> u64 {
    sleep(Duration::from_millis(if numero == 0 { 100 } else { 20 })).await;
    numero
}

#[tokio::main]
async fn main() {
    let reloj = Instant::now();
    let segun_llegan: Vec<u64> = stream::iter(0..12)
        .map(descargar)
        .buffer_unordered(4)
        .collect()
        .await;
    println!("{segun_llegan:?}");
    println!(
        "¿Bastante menos que en fila? {}",
        reloj.elapsed() < Duration::from_millis(250)
    );

    let en_orden: Vec<u64> = stream::iter(0..12)
        .map(descargar)
        .buffered(4)
        .collect()
        .await;
    println!("{en_orden:?}");
}
