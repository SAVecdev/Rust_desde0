use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;

fn anotar(ruta: &Path, texto: &str) -> io::Result<()> {
    let mut archivo = OpenOptions::new().create(true).append(true).open(ruta)?;
    writeln!(archivo, "{texto}")
}

fn buscar(ruta: &Path, palabra: &str) -> io::Result<Vec<(usize, String)>> {
    let lector = BufReader::new(File::open(ruta)?);
    let mut encontradas = Vec::new();
    for (i, linea) in lector.lines().enumerate() {
        let linea = linea?;
        if linea.contains(palabra) {
            encontradas.push((i + 1, linea));
        }
    }
    Ok(encontradas)
}

fn main() -> io::Result<()> {
    let carpeta = std::env::temp_dir().join("diario-rust");
    fs::create_dir_all(&carpeta)?;
    let ruta = carpeta.join("2026.txt");

    anotar(&ruta, "lunes: aprendo a leer archivos")?;
    anotar(&ruta, "martes: llueve")?;
    anotar(&ruta, "miércoles: aprendo a escribirlos")?;

    for (numero, linea) in buscar(&ruta, "aprendo")? {
        println!("{numero}: {linea}");
    }
    println!("{} bytes", fs::metadata(&ruta)?.len());

    fs::remove_dir_all(&carpeta)?;
    println!("¿Existe? {}", ruta.exists());
    Ok(())
}
