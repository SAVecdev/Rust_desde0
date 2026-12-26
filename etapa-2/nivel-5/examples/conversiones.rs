use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
enum ErrorLinea {
    FaltaComa,
    Numero(ParseIntError),
}

impl fmt::Display for ErrorLinea {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::FaltaComa => write!(f, "se escribe nombre,unidades"),
            Self::Numero(_) => write!(f, "las unidades no son un número"),
        }
    }
}

impl Error for ErrorLinea {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::FaltaComa => None,
            Self::Numero(causa) => Some(causa),
        }
    }
}

impl From<ParseIntError> for ErrorLinea {
    fn from(causa: ParseIntError) -> Self {
        Self::Numero(causa)
    }
}

fn leer(linea: &str) -> Result<(String, u32), ErrorLinea> {
    let (nombre, unidades) = linea.split_once(',').ok_or(ErrorLinea::FaltaComa)?;
    let unidades = unidades.trim().parse()?;
    Ok((nombre.trim().to_string(), unidades))
}

fn main() {
    for linea in ["clavo, 30", "clavo", "clavo, x"] {
        match leer(linea) {
            Ok((nombre, n)) => println!("{n} de {nombre}"),
            Err(e) => {
                println!("«{linea}»: {e}");
                if let Some(causa) = e.source() {
                    println!("   porque: {causa}");
                }
            }
        }
    }
}
