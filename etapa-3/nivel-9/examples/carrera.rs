use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn servidor(nombre: &'static str, milis: u64) -> &'static str {
    sleep(Duration::from_millis(milis)).await;
    println!("  ({nombre} ha terminado)");
    nombre
}

#[tokio::main]
async fn main() {
    let ganador = tokio::select! {
        r = servidor("Madrid", 50) => r,
        r = servidor("Lima", 150) => r,
    };
    println!("Contesta {ganador}");

    sleep(Duration::from_millis(200)).await;
    println!("Lima no ha llegado a terminar");

    match timeout(Duration::from_millis(30), servidor("Tokio", 100)).await {
        Ok(r) => println!("Contesta {r}"),
        Err(_) => println!("Tokio tarda demasiado"),
    }
}
