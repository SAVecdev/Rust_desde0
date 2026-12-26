use std::time::Duration;
use tokio::time::{Instant, sleep};

async fn conectar(mut fallos: u32) -> u32 {
    let mut espera = Duration::from_secs(1);
    let mut intentos = 1;
    while fallos > 0 {
        sleep(espera).await;
        espera *= 2;
        intentos += 1;
        fallos -= 1;
    }
    intentos
}

#[tokio::main(flavor = "current_thread", start_paused = true)]
async fn main() {
    let de_verdad = std::time::Instant::now();
    let inicio = Instant::now();
    println!("{} intentos", conectar(5).await);
    println!("Según Tokio: {:?}", inicio.elapsed());
    println!(
        "De verdad, ¿menos de un segundo? {}",
        de_verdad.elapsed().as_secs() == 0
    );
}
