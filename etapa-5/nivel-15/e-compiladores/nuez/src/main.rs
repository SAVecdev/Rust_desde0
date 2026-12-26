use nuez::{analizar, maquina, nativo, optimiza};
use std::error::Error;
use std::path::Path;
use std::process::{Command, ExitCode};

const USO: &str = "\
uso: nuez ejecutar ARCHIVO     traduce a instrucciones y ejecuta
     nuez interpretar ARCHIVO  ejecuta en la máquina virtual
     nuez compilar ARCHIVO     crea un ejecutable
     nuez ver ARCHIVO [ri | optimizada | maquina]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match hacer(&args) {
        Ok(codigo) => codigo,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn hacer(args: &[&str]) -> Result<ExitCode, Box<dyn Error>> {
    let [orden, archivo, resto @ ..] = args else {
        return Err(USO.into());
    };
    let texto = std::fs::read_to_string(archivo).map_err(|e| format!("{archivo}: {e}"))?;
    let mut ri = match analizar(&texto) {
        Ok(ri) => ri,
        Err(errores) => {
            for e in &errores {
                eprintln!("{}", e.dibujar(&texto));
            }
            return Err(format!("{archivo}: {} errores", errores.len()).into());
        }
    };
    if (*orden, resto) == ("ver", &["ri"][..]) {
        print!("{ri}");
        return Ok(ExitCode::SUCCESS);
    }
    optimiza::optimizar(&mut ri);
    match (*orden, resto) {
        ("ejecutar", []) => {
            nativo::EnMemoria::nuevo(&ri)?.ejecutar();
        }
        ("interpretar", []) => {
            let r = maquina::ensamblar(&ri).ejecutar(u64::MAX, |n| println!("{n}"));
            if let Err(fallo) = r {
                eprintln!("fallo: {fallo}");
                return Ok(ExitCode::from(3));
            }
        }
        ("compilar", []) => {
            let destino = compilar(Path::new(archivo), &nativo::objeto(&ri)?)?;
            println!("creado {destino}");
        }
        ("ver", ["optimizada"]) => print!("{ri}"),
        ("ver", ["maquina"]) => print!("{}", maquina::ensamblar(&ri)),
        _ => return Err(USO.into()),
    }
    Ok(ExitCode::SUCCESS)
}

/// Une el objeto con el soporte. `rustc` ya sabe llamar al enlazador de cada sistema.
fn compilar(archivo: &Path, objeto: &[u8]) -> Result<String, Box<dyn Error>> {
    let de_paso = std::env::temp_dir().join(format!("nuez-{}", std::process::id()));
    std::fs::create_dir_all(&de_paso)?;
    let (o, s) = (de_paso.join("programa.o"), de_paso.join("soporte.rs"));
    std::fs::write(&o, objeto)?;
    std::fs::write(&s, include_str!("soporte.rs"))?;
    let nombre = archivo.file_stem().ok_or("el archivo no tiene nombre")?;
    let destino = Path::new(nombre).with_extension(std::env::consts::EXE_EXTENSION);
    let mut enlace = std::ffi::OsString::from("link-arg=");
    enlace.push(&o);
    let estado = Command::new("rustc")
        .args(["--edition", "2024", "-O", "-C"])
        .arg(enlace)
        .arg("-o")
        .args([&destino, &s])
        .status();
    std::fs::remove_dir_all(&de_paso)?;
    if !estado?.success() {
        return Err("el enlazador ha fallado".into());
    }
    Ok(destino.display().to_string())
}
