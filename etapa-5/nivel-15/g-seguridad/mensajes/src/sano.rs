//! La versión arreglada. Cada límite responde a un caso que encontró el fuzzer.
use crate::Dato;
use std::fmt;

/// Más hondo que esto no es un mensaje: es un ataque a la pila.
pub const HONDO: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fallo {
    Cortado,
    LetraRara(u8),
    TextoInvalido,
    DemasiadoHondo,
    SobranDatos,
}

impl fmt::Display for Fallo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Fallo::Cortado => f.write_str("el mensaje está cortado"),
            Fallo::LetraRara(l) => write!(f, "no hay datos de clase {:?}", char::from(*l)),
            Fallo::TextoInvalido => f.write_str("un texto no es UTF-8"),
            Fallo::DemasiadoHondo => write!(f, "más de {HONDO} listas una dentro de otra"),
            Fallo::SobranDatos => f.write_str("sobran datos al final"),
        }
    }
}
impl std::error::Error for Fallo {}

pub fn leer(mut b: &[u8]) -> Result<Dato, Fallo> {
    let dato = uno(&mut b, 0)?;
    if b.is_empty() {
        Ok(dato)
    } else {
        Err(Fallo::SobranDatos)
    }
}

/// El único sitio que avanza por los datos, y no puede pasarse.
fn sacar<'a>(b: &mut &'a [u8], n: usize) -> Result<&'a [u8], Fallo> {
    let (trozo, resto) = b.split_at_checked(n).ok_or(Fallo::Cortado)?;
    *b = resto;
    Ok(trozo)
}

fn fijo<const N: usize>(b: &mut &[u8]) -> Result<[u8; N], Fallo> {
    let (trozo, resto) = b.split_first_chunk().ok_or(Fallo::Cortado)?;
    *b = resto;
    Ok(*trozo)
}

fn uno(b: &mut &[u8], hondura: usize) -> Result<Dato, Fallo> {
    if hondura > HONDO {
        return Err(Fallo::DemasiadoHondo);
    }
    let [letra] = fijo(b)?;
    match letra {
        b'n' => Ok(Dato::Numero(i64::from_be_bytes(fijo(b)?))),
        b't' => {
            let largo = u32::from_be_bytes(fijo(b)?) as usize;
            let texto = std::str::from_utf8(sacar(b, largo)?);
            Ok(Dato::Texto(
                texto.map_err(|_| Fallo::TextoInvalido)?.to_string(),
            ))
        }
        b'l' => {
            let cuantos = u32::from_be_bytes(fijo(b)?) as usize;
            // El dato más corto ocupa 5 bytes: no caben más que estos.
            let mut lista = Vec::with_capacity(cuantos.min(b.len() / 5));
            for _ in 0..cuantos {
                lista.push(uno(b, hondura + 1)?);
            }
            Ok(Dato::Lista(lista))
        }
        otra => Err(Fallo::LetraRara(otra)),
    }
}
