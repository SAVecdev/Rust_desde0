use anyhow::{Context, Result};
use clap::Parser;
use indice::{indexar, indexar_en_orden, listar};
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// Busca palabras en todos los textos de una carpeta
#[derive(Parser)]
struct Opciones {
    /// Carpeta que se recorre
    carpeta: PathBuf,
    /// Palabra que se busca. Se puede repetir
    #[arg(long)]
    buscar: Vec<String>,
    /// Extensión de los archivos que se leen
    #[arg(long, default_value = "md")]
    extension: String,
    /// Trabajadores. Por defecto, los que recomienda el sistema
    #[arg(long)]
    hilos: Option<NonZeroUsize>,
    /// Compara el tiempo con el de un solo hilo
    #[arg(long)]
    medir: bool,
}

fn main() -> Result<()> {
    let opciones = Opciones::parse();
    let archivos = listar(&opciones.carpeta, &opciones.extension)
        .with_context(|| format!("no se puede recorrer {}", opciones.carpeta.display()))?;
    let hilos = match opciones.hilos {
        Some(n) => n,
        None => std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN),
    };

    let parar = Arc::new(AtomicBool::new(false));
    let aviso = Arc::clone(&parar);
    ctrlc::set_handler(move || aviso.store(true, Ordering::Relaxed))
        .context("no se puede vigilar Ctrl+C")?;

    let reloj = Instant::now();
    let informe = indexar(&archivos, hilos, &parar);
    let tiempo = reloj.elapsed();

    println!(
        "{} de {} archivos, {} palabras, {} distintas",
        informe.vistos,
        archivos.len(),
        informe.indice.total(),
        informe.indice.distintas()
    );
    if parar.load(Ordering::Relaxed) {
        eprintln!("Interrumpido: el resultado está incompleto");
    }
    for (numero, error) in &informe.fallos {
        eprintln!("no se puede leer {}: {error}", archivos[*numero].display());
    }
    for palabra in &opciones.buscar {
        let mut sitios = informe.indice.buscar(palabra);
        println!("«{palabra}» sale en {} archivos", sitios.len());
        sitios.sort_by_key(|(_, veces)| std::cmp::Reverse(*veces));
        for (numero, veces) in sitios.iter().take(5) {
            println!("{veces:>6}  {}", archivos[*numero].display());
        }
    }
    if opciones.medir && !parar.load(Ordering::Relaxed) {
        let reloj = Instant::now();
        let uno = indexar_en_orden(&archivos);
        let tiempo_uno = reloj.elapsed();
        anyhow::ensure!(uno.indice == informe.indice, "los resultados no coinciden");
        println!("en orden: {tiempo_uno:.1?}");
        println!(
            "en paralelo, {hilos}: {tiempo:.1?}, {:.1} veces más rápido",
            tiempo_uno.as_secs_f64() / tiempo.as_secs_f64()
        );
    }
    Ok(())
}
