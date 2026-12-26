use servicio::{api, datos, modelo::Modelo};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ruta = std::env::args()
        .nth(1)
        .unwrap_or("../explora/datos/viajes.parquet".into());
    // Antes de abrir la puerta: es trabajo largo y todavía no hay nadie esperando.
    let t = Instant::now();
    let modelo = Modelo::entrenar(&datos::horas(Path::new(&ruta))?);
    eprintln!("aprendido en {:.1?}", t.elapsed());
    println!("{:#?}", modelo.ficha);

    let puerta = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("en http://{}", puerta.local_addr()?);
    axum::serve(puerta, api::rutas(Arc::new(modelo))).await?;
    Ok(())
}
