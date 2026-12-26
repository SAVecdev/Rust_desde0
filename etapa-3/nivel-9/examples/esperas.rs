use std::time::{Duration, Instant};
use tokio::task::JoinSet;
use tokio::time::sleep;

async fn consultar(numero: u32) -> u32 {
    sleep(Duration::from_millis(200)).await;
    numero * 2
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let reloj = Instant::now();
    let mut consultas = JoinSet::new();
    for numero in 0..1000 {
        consultas.spawn(consultar(numero));
    }
    let suma: u32 = consultas.join_all().await.into_iter().sum();
    println!("Suma: {suma}");
    println!(
        "¿Menos de un segundo? {}",
        reloj.elapsed() < Duration::from_secs(1)
    );
}
