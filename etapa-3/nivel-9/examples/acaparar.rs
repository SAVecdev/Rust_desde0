use std::time::{Duration, Instant};
use tokio::task::JoinSet;

async fn consultar(numero: u32) -> u32 {
    std::thread::sleep(Duration::from_millis(100));
    numero * 2
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let reloj = Instant::now();
    let mut consultas = JoinSet::new();
    for numero in 0..10 {
        consultas.spawn(consultar(numero));
    }
    let suma: u32 = consultas.join_all().await.into_iter().sum();
    let decimas = reloj.elapsed().as_millis() / 100;
    println!("Suma: {suma}, en {decimas} décimas de segundo");
}
