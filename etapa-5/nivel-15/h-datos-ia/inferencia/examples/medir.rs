//! ¿Compensa juntar? Tiempo por imagen según el tamaño del lote.
use inferencia::cifras::{PIXELES, muchas};
use inferencia::modelo::Modelo;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let modelo = Modelo::cargar()?;
    let (_, dibujos) = muchas(3, 256);
    modelo.clasificar(&dibujos)?; // la primera siempre es más lenta: no cuenta
    println!(
        "{:>5}{:>14}{:>14}{:>16}",
        "lote", "mitad de", "99 de cada", "microsegundos"
    );
    println!(
        "{:>5}{:>14}{:>14}{:>16}",
        "", "las veces", "100 veces", "por imagen"
    );
    for lote in [1, 4, 32, 256] {
        let mut tiempos: Vec<f64> = (0..2000)
            .map(|_| {
                let t = Instant::now();
                modelo
                    .clasificar(&dibujos[..lote * PIXELES])
                    .map(|_| t.elapsed().as_secs_f64() * 1e6)
            })
            .collect::<Result<_, _>>()?;
        tiempos.sort_by(f64::total_cmp);
        let (mitad, casi_todas) = (tiempos[1000], tiempos[1980]);
        println!(
            "{lote:>5}{mitad:>12.1}µs{casi_todas:>12.1}µs{:>16.2}",
            mitad / lote as f64
        );
    }
    Ok(())
}
