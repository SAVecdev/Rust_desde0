use std::time::Duration;
use tokio::time::sleep;
use tracing::{info, instrument, warn};

#[instrument(skip(clave))]
async fn entrar(usuario: &str, clave: &str) -> bool {
    info!("comprobando");
    sleep(Duration::from_millis(10)).await;
    let bien = clave.len() > 8;
    if !bien {
        warn!(largo = clave.len(), "clave demasiado corta");
    }
    bien
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_target(false)
        .init();
    tokio::join!(biased; entrar("ana", "contraseña-larga"), entrar("luis", "1234"));
}
