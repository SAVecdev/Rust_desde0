use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let permisos = Arc::new(Semaphore::new(5));
    let (ahora, maximo) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let mut tareas = JoinSet::new();
    for _ in 0..200 {
        let permiso = Arc::clone(&permisos).acquire_owned().await.unwrap();
        let (ahora, maximo) = (Arc::clone(&ahora), Arc::clone(&maximo));
        tareas.spawn(async move {
            let _permiso = permiso;
            maximo.fetch_max(ahora.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
            sleep(Duration::from_millis(1)).await;
            ahora.fetch_sub(1, Ordering::SeqCst);
        });
    }
    let hechas = tareas.join_all().await.len();
    println!(
        "{hechas} hechas, {} a la vez como mucho",
        maximo.load(Ordering::SeqCst)
    );
}
