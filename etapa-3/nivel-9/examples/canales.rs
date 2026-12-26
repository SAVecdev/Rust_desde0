use tokio::sync::{broadcast, watch};

#[tokio::main]
async fn main() {
    let (tx, mut ana) = broadcast::channel(16);
    let mut luis = tx.subscribe();
    tx.send("hola").unwrap();
    tx.send("¿estáis?").unwrap();
    println!(
        "Ana: {} {}",
        ana.recv().await.unwrap(),
        ana.recv().await.unwrap()
    );
    println!("Luis: {}", luis.recv().await.unwrap());

    let (precio, mut pantalla) = watch::channel(900);
    for nuevo in [910, 925, 950] {
        precio.send(nuevo).unwrap();
    }
    pantalla.changed().await.unwrap();
    println!(
        "La pantalla solo ve el último: {}",
        *pantalla.borrow_and_update()
    );
}
