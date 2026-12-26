use laboratorio::{corregido::Corregido, http::servir, vulnerable::Vulnerable};
use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    let fotos = PathBuf::from("fotos");
    match std::env::args().nth(1).as_deref() {
        Some("vulnerable") => servir(8080, &mut Vulnerable::nuevo(fotos)),
        Some("corregido") => servir(8080, &mut Corregido::nuevo(fotos)?),
        _ => {
            eprintln!("uso: laboratorio vulnerable | corregido");
            std::process::exit(2);
        }
    }
}
