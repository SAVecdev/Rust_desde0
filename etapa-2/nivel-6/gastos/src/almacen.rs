use crate::Cuaderno;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use thiserror::Error;

const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Sobre<T> {
    version: u32,
    cuaderno: T,
}

#[derive(Deserialize)]
struct SoloVersion {
    version: u32,
}

/// Qué falló al leer o escribir el archivo.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ErrorAlmacen {
    /// El sistema operativo no pudo leerlo.
    #[error("no se puede leer {ruta}", ruta = .ruta.display())]
    Leer {
        /// Archivo que se intentó leer.
        ruta: PathBuf,
        /// Motivo del sistema.
        source: io::Error,
    },
    /// El sistema operativo no pudo escribirlo.
    #[error("no se puede guardar {ruta}", ruta = .ruta.display())]
    Escribir {
        /// Archivo que se intentó escribir.
        ruta: PathBuf,
        /// Motivo del sistema.
        source: io::Error,
    },
    /// El contenido no es un cuaderno.
    #[error("{ruta} no es un cuaderno válido", ruta = .ruta.display())]
    Formato {
        /// Archivo con el problema.
        ruta: PathBuf,
        /// Dónde está el problema.
        source: serde_json::Error,
    },
    /// Lo escribió una versión más nueva del programa.
    #[error("{ruta} usa el formato {version} y este programa llega al {VERSION}", ruta = .ruta.display())]
    Version {
        /// Archivo con el problema.
        ruta: PathBuf,
        /// Formato encontrado.
        version: u32,
    },
}

/// Lee un cuaderno. Si el archivo no existe, devuelve uno en blanco.
///
/// # Errors
///
/// Falla si el archivo no se puede leer, no es un cuaderno o es de una
/// versión más nueva.
pub fn cargar(ruta: &Path) -> Result<Cuaderno, ErrorAlmacen> {
    let texto = match File::open(ruta).and_then(|f| io::read_to_string(BufReader::new(f))) {
        Ok(texto) => texto,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Cuaderno::nuevo()),
        Err(source) => {
            return Err(ErrorAlmacen::Leer {
                ruta: ruta.to_path_buf(),
                source,
            });
        }
    };
    let formato = |source| ErrorAlmacen::Formato {
        ruta: ruta.to_path_buf(),
        source,
    };
    let SoloVersion { version } = serde_json::from_str(&texto).map_err(formato)?;
    if version > VERSION {
        return Err(ErrorAlmacen::Version {
            ruta: ruta.to_path_buf(),
            version,
        });
    }
    let sobre: Sobre<Cuaderno> = serde_json::from_str(&texto).map_err(formato)?;
    Ok(sobre.cuaderno)
}

/// Guarda un cuaderno sin dejar nunca el archivo a medias.
///
/// # Errors
///
/// Falla si no se puede escribir. El archivo anterior queda intacto.
pub fn guardar(ruta: &Path, cuaderno: &Cuaderno) -> Result<(), ErrorAlmacen> {
    let mut nombre = ruta.as_os_str().to_owned();
    nombre.push(".nuevo");
    let provisional = PathBuf::from(nombre);
    let escribir = || -> io::Result<()> {
        let mut salida = BufWriter::new(File::create(&provisional)?);
        let sobre = Sobre {
            version: VERSION,
            cuaderno,
        };
        serde_json::to_writer_pretty(&mut salida, &sobre)?;
        writeln!(salida)?;
        salida.into_inner()?.sync_all()?;
        fs::rename(&provisional, ruta)
    };
    escribir().map_err(|source| ErrorAlmacen::Escribir {
        ruta: ruta.to_path_buf(),
        source,
    })
}
