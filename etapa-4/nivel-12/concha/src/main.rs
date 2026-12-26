use concha::{Sesion, Siguiente};
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader, IsTerminal, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    match repl() {
        Ok(codigo) => ExitCode::from(codigo),
        Err(e) => {
            eprintln!("concha: {e}");
            ExitCode::from(2)
        }
    }
}

fn repl() -> Result<u8, Box<dyn Error>> {
    // Ctrl+C llega a todos los procesos de la consola. Los hijos terminan y
    // el intérprete, que lo atiende sin hacer nada, sigue vivo.
    ctrlc::set_handler(|| {})?;

    let (mut lector, conversar): (Box<dyn BufRead>, bool) = match env::args_os().nth(1) {
        Some(ruta) => {
            let archivo = File::open(&ruta).map_err(|e| format!("{}: {e}", ruta.display()))?;
            (Box::new(BufReader::new(archivo)), false)
        }
        None => (Box::new(io::stdin().lock()), io::stdin().is_terminal()),
    };
    let mut sesion = Sesion::nueva();
    let mut linea = String::new();
    loop {
        if conversar {
            eprint!("{} $ ", env::current_dir()?.display());
            io::stderr().flush()?;
        }
        linea.clear();
        if lector.read_line(&mut linea)? == 0 {
            return Ok(sesion.codigo() as u8);
        }
        if let Siguiente::Salir(codigo) = sesion.ejecutar(&linea, &mut io::stderr())? {
            return Ok(codigo);
        }
    }
}
