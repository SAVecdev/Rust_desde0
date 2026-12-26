use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time::sleep;

async fn consultar(tienda: u32) -> Result<u32, String> {
    sleep(Duration::from_millis(u64::from(tienda % 10) * 10)).await;
    if tienda % 25 == 0 {
        Err(format!("la tienda {tienda} no contesta"))
    } else {
        Ok(tienda * 100)
    }
}

#[tokio::main]
async fn main() {
    let mut tareas = JoinSet::new();
    for tienda in 1..=100 {
        tareas.spawn(consultar(tienda));
    }

    let (mut total, mut fallos) = (0, Vec::new());
    while let Some(fin) = tareas.join_next().await {
        match fin {
            Ok(Ok(precio)) => total += precio,
            Ok(Err(motivo)) => fallos.push(motivo),
            Err(e) => println!("una tarea ha entrado en pánico: {e}"),
        }
    }
    fallos.sort();
    println!("Total: {total}");
    println!("{fallos:#?}");
}
