use std::time::{Duration, Instant};
use tokio::task::spawn_blocking;
use tokio::time::interval;

fn cifrar() -> u64 {
    std::thread::sleep(Duration::from_millis(300));
    42
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let inicio = Instant::now();
    let latidos = tokio::spawn(async move {
        let mut reloj = interval(Duration::from_millis(50));
        let mut cuenta = 0;
        while inicio.elapsed() < Duration::from_millis(280) {
            reloj.tick().await;
            cuenta += 1;
        }
        cuenta
    });
    let r = spawn_blocking(cifrar).await.unwrap();
    println!(
        "resultado {r}, ¿latidos mientras tanto? {}",
        latidos.await.unwrap() >= 4
    );
}
