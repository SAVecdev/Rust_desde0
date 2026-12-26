use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn cobrar() {
    println!("empiezo a cobrar");
    sleep(Duration::from_millis(60)).await;
    println!("cobrado del todo");
}

async fn atender() {
    let cobro = tokio::spawn(cobrar());
    let _ = cobro.await;
}

#[tokio::main]
async fn main() {
    let r = timeout(Duration::from_millis(20), atender()).await;
    println!("el cliente se ha ido: {}", r.is_err());
    sleep(Duration::from_millis(80)).await;
}
