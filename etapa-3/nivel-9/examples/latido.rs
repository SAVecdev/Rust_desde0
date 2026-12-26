use std::time::Duration;
use tokio::time::{Instant, interval};

async fn vigilar(cada: Duration, vueltas: u32) -> Duration {
    let mut reloj = interval(cada);
    reloj.tick().await;
    let mut peor = Duration::ZERO;
    for _ in 0..vueltas {
        let antes = Instant::now();
        reloj.tick().await;
        peor = peor.max(antes.elapsed().saturating_sub(cada));
    }
    peor
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let latido = tokio::spawn(vigilar(Duration::from_millis(10), 20));
    tokio::time::sleep(Duration::from_millis(50)).await;
    std::thread::sleep(Duration::from_millis(120));
    let peor = latido.await.unwrap();
    println!(
        "¿Alguien ha acaparado más de 90 ms? {}",
        peor.as_millis() > 90
    );
}
