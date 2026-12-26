use std::time::Duration;
use tokio::time::sleep;

async fn reintentar<T, E>(
    veces: u32,
    mut operacion: impl AsyncFnMut(u32) -> Result<T, E>,
) -> Result<T, E> {
    let mut intento = 1;
    loop {
        match operacion(intento).await {
            Err(_) if intento < veces => {
                sleep(Duration::from_millis(10 * 2_u64.pow(intento))).await;
                intento += 1;
            }
            fin => return fin,
        }
    }
}

#[tokio::main]
async fn main() {
    let mut diario = Vec::new();
    let r = reintentar(5, async |n| {
        diario.push(n);
        sleep(Duration::from_millis(1)).await;
        if n < 3 { Err("ocupado") } else { Ok("hecho") }
    })
    .await;
    println!("{r:?} tras los intentos {diario:?}");
}
