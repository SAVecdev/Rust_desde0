use std::time::Duration;
use tokio::sync::watch;
use tokio::time::sleep;

/// Pasa a `false` cuando pase una hora sin usarse.
pub fn sesion() -> watch::Receiver<bool> {
    let (tx, rx) = watch::channel(true);
    tokio::spawn(async move {
        sleep(Duration::from_secs(3600)).await;
        let _ = tx.send(false);
    });
    rx
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn caduca_a_la_hora() {
        let viva = sesion();
        sleep(Duration::from_secs(3599)).await;
        assert!(*viva.borrow());
        sleep(Duration::from_secs(2)).await;
        assert!(!*viva.borrow());
    }
}

fn main() {}
