use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn cafe(nombre: &str) -> String {
    sleep(Duration::from_millis(300)).await;
    format!("café de {nombre}")
}

#[tokio::main]
async fn main() {
    let reloj = Instant::now();
    let a = cafe("Ana").await;
    let b = cafe("Luis").await;
    println!("{a} y {b}: {} décimas", reloj.elapsed().as_millis() / 100);

    let reloj = Instant::now();
    let (a, b) = tokio::join!(cafe("Ana"), cafe("Luis"));
    println!("{a} y {b}: {} décimas", reloj.elapsed().as_millis() / 100);
}
