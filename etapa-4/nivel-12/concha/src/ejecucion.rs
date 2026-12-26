use crate::{Linea, Orden, Salida};
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

/// Por qué no se ha podido poner en marcha una línea.
#[derive(Debug)]
pub enum Fallo {
    Archivo(PathBuf, io::Error),
    Programa(String, io::Error),
}

impl fmt::Display for Fallo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Archivo(ruta, e) => write!(f, "{}: {e}", ruta.display()),
            Self::Programa(nombre, e) if e.kind() == io::ErrorKind::NotFound => {
                write!(f, "no encuentro el programa `{nombre}`")
            }
            Self::Programa(nombre, e) => write!(f, "{nombre}: {e}"),
        }
    }
}

impl std::error::Error for Fallo {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Archivo(_, e) | Self::Programa(_, e) => Some(e),
        }
    }
}

/// Pone en marcha todas las órdenes de una línea, conectadas entre sí.
///
/// Devuelve los procesos sin esperarlos, en el orden en que se escribieron.
/// Si alguno no arranca, termina y recoge los que ya estaban en marcha.
pub fn lanzar(linea: &Linea) -> Result<Vec<Child>, Fallo> {
    // Los archivos se abren antes: si falta alguno, no se ejecuta nada.
    let mut entrada = match &linea.entrada {
        Some(ruta) => File::open(ruta)
            .map_err(|e| Fallo::Archivo(ruta.clone(), e))?
            .into(),
        // Lo que va en segundo plano no debe quitarle el teclado a nadie.
        None if linea.en_segundo_plano => Stdio::null(),
        None => Stdio::inherit(),
    };
    let mut salida = Some(abrir_salida(&linea.salida)?);

    let mut hijos: Vec<Child> = Vec::with_capacity(linea.ordenes.len());
    let ultima = linea.ordenes.len() - 1;
    for (i, orden) in linea.ordenes.iter().enumerate() {
        let hacia = if i == ultima {
            salida.take().expect("solo hay una última")
        } else {
            Stdio::piped()
        };
        match arrancar(orden, entrada, hacia) {
            Ok(mut hijo) => {
                entrada = hijo.stdout.take().map_or_else(Stdio::null, Stdio::from);
                hijos.push(hijo);
            }
            Err(e) => {
                for mut hijo in hijos {
                    // Puede que ya haya terminado: entonces no hay que matarlo.
                    let _ = hijo.kill();
                    let _ = hijo.wait();
                }
                return Err(Fallo::Programa(orden.programa.clone(), e));
            }
        }
    }
    Ok(hijos)
}

fn arrancar(orden: &Orden, entrada: Stdio, salida: Stdio) -> io::Result<Child> {
    Command::new(&orden.programa)
        .args(&orden.argumentos)
        .stdin(entrada)
        .stdout(salida)
        .spawn()
}

fn abrir_salida(salida: &Salida) -> Result<Stdio, Fallo> {
    let (ruta, archivo) = match salida {
        Salida::Pantalla => return Ok(Stdio::inherit()),
        Salida::Archivo(ruta) => (ruta, File::create(ruta)),
        Salida::AlFinalDe(ruta) => (
            ruta,
            OpenOptions::new().create(true).append(true).open(ruta),
        ),
    };
    archivo
        .map(Stdio::from)
        .map_err(|e| Fallo::Archivo(ruta.clone(), e))
}
