use rutas::{Criterio, Red};
use std::error::Error;
use std::process::ExitCode;

const USO: &str = "Uso: rutas ARCHIVO ORIGEN DESTINO [--paradas]";

fn main() -> ExitCode {
    let mut argumentos: Vec<String> = std::env::args().skip(1).collect();
    let criterio = match argumentos.iter().position(|a| a == "--paradas") {
        Some(i) => {
            argumentos.remove(i);
            Criterio::Paradas
        }
        None => Criterio::Minutos,
    };
    let [archivo, origen, destino] = &argumentos[..] else {
        eprintln!("{USO}");
        return ExitCode::from(2);
    };
    match buscar(archivo, origen, destino, criterio) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => {
            eprintln!("No hay camino entre {origen} y {destino}");
            ExitCode::from(1)
        }
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::from(2)
        }
    }
}

fn buscar(
    archivo: &str,
    origen: &str,
    destino: &str,
    criterio: Criterio,
) -> Result<bool, Box<dyn Error>> {
    let texto = std::fs::read_to_string(archivo).map_err(|e| format!("{archivo}: {e}"))?;
    let red: Red = texto.parse()?;
    let Some(ruta) = red.ruta(origen, destino, criterio)? else {
        return Ok(false);
    };
    println!("{}", ruta.paradas.join(" → "));
    let tramos = ruta.paradas.len() - 1;
    let palabra = if tramos == 1 { "tramo" } else { "tramos" };
    println!("{} minutos, {tramos} {palabra}", ruta.minutos);
    Ok(true)
}
