use inferencia::{api, lotes, modelo::Modelo};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let ajustes = lotes::Ajustes {
        lote: 32,
        espera: Duration::from_millis(2),
        cola: 256,
    };
    let cola = lotes::Cola::abrir(Modelo::cargar()?, ajustes);
    let puerta = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("en http://{}", puerta.local_addr()?);
    axum::serve(puerta, api::rutas(cola)).await?;
    Ok(())
}
