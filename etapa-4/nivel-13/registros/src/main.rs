use registros::{Resumen, bytes, escribir_informe, generar, paralela, prestada, sencilla};
use std::error::Error;
use std::io::{self, BufWriter, Write};
use std::num::NonZeroUsize;
use std::process::ExitCode;
use std::time::Instant;
use std::{env, fs, thread};

const USO: &str = "Uso:
  registros generar LÍNEAS ARCHIVO
  registros analizar ARCHIVO [sencilla|prestada|bytes|paralela]";

fn main() -> ExitCode {
    let argumentos: Vec<String> = env::args().skip(1).collect();
    let argumentos: Vec<&str> = argumentos.iter().map(String::as_str).collect();
    let resultado = match argumentos[..] {
        ["generar", lineas, archivo] => crear(lineas, archivo),
        ["analizar", archivo] => analizar(archivo, "paralela"),
        ["analizar", archivo, version] => analizar(archivo, version),
        _ => {
            eprintln!("{USO}");
            return ExitCode::from(2);
        }
    };
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("registros: {e}");
            ExitCode::FAILURE
        }
    }
}

fn crear(lineas: &str, archivo: &str) -> Result<(), Box<dyn Error>> {
    fs::write(archivo, generar(lineas.parse()?, 2026))?;
    Ok(())
}

fn analizar(archivo: &str, version: &str) -> Result<(), Box<dyn Error>> {
    let hilos = thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
    let analizar: &dyn Fn(&str) -> Resumen = match version {
        "sencilla" => &sencilla,
        "prestada" => &prestada,
        "bytes" => &bytes,
        "paralela" => &|texto| paralela(texto, hilos),
        otra => return Err(format!("no conozco la versión `{otra}`").into()),
    };
    let antes = Instant::now();
    let texto = fs::read_to_string(archivo).map_err(|e| format!("{archivo}: {e}"))?;
    let leido = antes.elapsed();
    let resumen = analizar(&texto);
    let total = antes.elapsed();

    let mut salida = BufWriter::new(io::stdout().lock());
    escribir_informe(&resumen, 5, &mut salida)?;
    salida.flush()?;
    eprintln!(
        "leer {:.1} ms, analizar {:.1} ms",
        leido.as_secs_f64() * 1e3,
        (total - leido).as_secs_f64() * 1e3
    );
    Ok(())
}
