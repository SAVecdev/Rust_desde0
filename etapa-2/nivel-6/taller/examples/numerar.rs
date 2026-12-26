use std::io::{self, BufRead, Write};
use std::process::ExitCode;

fn numerar(entrada: impl BufRead, mut salida: impl Write, palabra: &str) -> io::Result<usize> {
    let mut encontradas = 0;
    for (i, linea) in entrada.lines().enumerate() {
        let linea = linea?;
        if linea.contains(palabra) {
            writeln!(salida, "{:>3}  {linea}", i + 1)?;
            encontradas += 1;
        }
    }
    Ok(encontradas)
}

fn main() -> ExitCode {
    let mut argumentos = std::env::args().skip(1);
    let palabra = argumentos.next().unwrap_or_default();
    if argumentos.next().is_some() {
        eprintln!("Uso: numerar [PALABRA] < texto");
        return ExitCode::from(2);
    }
    match numerar(io::stdin().lock(), io::stdout().lock(), &palabra) {
        Ok(0) => ExitCode::from(1),
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
