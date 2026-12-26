use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tokio::time::{MissedTickBehavior, interval, sleep};

async fn atender(mut pedidos: mpsc::Receiver<u32>, mut parar: oneshot::Receiver<()>) -> u32 {
    let mut reloj = interval(Duration::from_millis(40));
    reloj.set_missed_tick_behavior(MissedTickBehavior::Delay);
    reloj.tick().await;
    let mut total = 0;
    loop {
        tokio::select! {
            Some(importe) = pedidos.recv() => {
                total += importe;
                println!("pedido de {importe}");
            }
            _ = reloj.tick() => println!("resumen: {total}"),
            _ = &mut parar => {
                println!("me piden parar");
                return total;
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let (tx, rx) = mpsc::channel(8);
    let (parar, orden) = oneshot::channel();
    let mostrador = tokio::spawn(atender(rx, orden));

    tx.send(10).await.unwrap();
    tx.send(5).await.unwrap();
    sleep(Duration::from_millis(60)).await;
    tx.send(7).await.unwrap();
    sleep(Duration::from_millis(5)).await;
    parar.send(()).unwrap();
    println!("total {}", mostrador.await.unwrap());
}
