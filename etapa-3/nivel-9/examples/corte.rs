use std::time::Duration;
use tokio::time::{sleep, timeout};

struct Cartel(&'static str);

impl Drop for Cartel {
    fn drop(&mut self) {
        println!("  se retira el cartel «{}»", self.0);
    }
}

async fn transferir() {
    let _cartel = Cartel("en obras");
    println!("  saco 30 de la cuenta de Ana");
    sleep(Duration::from_millis(100)).await;
    println!("  meto 30 en la cuenta de Luis");
}

#[tokio::main]
async fn main() {
    let r = timeout(Duration::from_millis(50), transferir()).await;
    println!("¿A tiempo? {}", r.is_ok());
}
