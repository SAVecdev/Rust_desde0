use std::path::PathBuf;
use std::process::ExitCode;
use superficie::{PISTAS, revisar};

fn main() -> ExitCode {
    let Some(raiz) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("uso: superficie CARPETA");
        return ExitCode::from(2);
    };
    let informe = match revisar(&raiz) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("no se puede leer {}: {e}", raiz.display());
            return ExitCode::FAILURE;
        }
    };
    println!("{} líneas de código", informe.lineas);
    for que in &informe.al_compilar {
        println!("\nSE EJECUTA AL COMPILAR: {que}");
    }
    for (i, pista) in PISTAS.iter().enumerate() {
        let mut suyos = informe.hallazgos.iter().filter(|h| h.pista == i).peekable();
        if suyos.peek().is_some() {
            println!("\n{} · {}", pista.nombre, pista.pregunta);
        }
        for h in suyos {
            // {:?} escapa los caracteres raros que podrían engañar a tu terminal.
            println!("  {}:{}  {:?}", h.archivo.display(), h.linea, h.texto);
        }
    }
    ExitCode::SUCCESS
}
