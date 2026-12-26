use anyhow::{Context, Result, ensure};
use std::fs;
use std::path::Path;

fn leer_edad(ruta: &Path) -> Result<u8> {
    let texto =
        fs::read_to_string(ruta).with_context(|| format!("no se puede leer {}", ruta.display()))?;
    let edad: u8 = texto
        .trim()
        .parse()
        .with_context(|| format!("«{}» no es una edad", texto.trim()))?;
    ensure!(edad >= 18, "hace falta ser mayor de edad y tienes {edad}");
    Ok(edad)
}

fn main() -> Result<()> {
    let ruta = std::env::temp_dir().join("edad-rust.txt");
    for contenido in ["36", "trescientos", "300", "12"] {
        fs::write(&ruta, contenido)?;
        match leer_edad(&ruta) {
            Ok(edad) => println!("bien: {edad}"),
            Err(e) => println!("mal: {e:#}"),
        }
    }
    fs::remove_file(&ruta)?;
    Ok(())
}
