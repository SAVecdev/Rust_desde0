use std::time::Duration;
use tokio::time::{sleep, timeout};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

async fn trabajar(numero: u32, parar: CancellationToken) {
    let mut lotes = 0;
    loop {
        tokio::select! {
            biased;
            () = parar.cancelled() => break,
            () = sleep(Duration::from_millis(5)) => {}
        }
        // El lote va fuera del select!: una vez empezado, se termina.
        sleep(Duration::from_millis(10 * u64::from(numero))).await;
        lotes += 1;
    }
    println!(
        "trabajador {numero}: guardo y me voy, ¿he hecho algo? {}",
        lotes > 0
    );
}

#[tokio::main]
async fn main() {
    let parar = CancellationToken::new();
    let tareas = TaskTracker::new();
    for numero in 1..=3 {
        tareas.spawn(trabajar(numero, parar.clone()));
    }

    sleep(Duration::from_millis(100)).await;
    println!("Aviso: cerramos");
    parar.cancel();
    tareas.close();
    match timeout(Duration::from_secs(5), tareas.wait()).await {
        Ok(()) => println!("Todos fuera"),
        Err(_) => println!("Quedan {} que no hacen caso", tareas.len()),
    }
}
