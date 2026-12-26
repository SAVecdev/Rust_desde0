//! Registro previo: primero se apunta lo que se va a hacer, y luego se hace.
//!
//! Cada apunte es `largo (4) | suma (4) | contenido`.

use crate::disco::Disco;
use crate::suma::crc32;
use std::io;

/// Añade un apunte y no vuelve hasta que está a salvo.
pub fn apuntar(disco: &mut impl Disco, nombre: &str, contenido: &[u8]) -> io::Result<()> {
    let mut bytes = Vec::with_capacity(8 + contenido.len());
    bytes.extend((contenido.len() as u32).to_le_bytes());
    bytes.extend(crc32(contenido).to_le_bytes());
    bytes.extend(contenido);
    disco.anadir(nombre, &bytes)?;
    disco.sincronizar(nombre)
}

/// Lo que se pudo leer de un diario.
#[derive(Debug, PartialEq, Eq)]
pub struct Lectura {
    pub apuntes: Vec<Vec<u8>>,
    /// Bytes hasta el final del último apunte bueno.
    pub buenos: u64,
    /// Bytes que sobran detrás, restos de una escritura a medias.
    pub sobran: u64,
}

/// Lee apuntes hasta el final o hasta el primero que no esté entero.
pub fn leer(bytes: &[u8]) -> Lectura {
    let mut apuntes = Vec::new();
    let mut resto = bytes;
    while let Some((cabecera, cola)) = resto.split_first_chunk::<8>() {
        let [a, b, c, d, e, f, g, h] = *cabecera;
        let largo = u32::from_le_bytes([a, b, c, d]) as usize;
        let suma = u32::from_le_bytes([e, f, g, h]);
        let Some((contenido, siguiente)) = cola.split_at_checked(largo) else {
            break;
        };
        if crc32(contenido) != suma {
            break;
        }
        apuntes.push(contenido.to_vec());
        resto = siguiente;
    }
    Lectura {
        apuntes,
        buenos: (bytes.len() - resto.len()) as u64,
        sobran: resto.len() as u64,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::disco::DiscoDePrueba;

    #[test]
    fn cualquier_corte_deja_un_prefijo() -> io::Result<()> {
        let mut d = DiscoDePrueba::nuevo();
        let todos = ["uno", "", "tres cosas", "cuatro"];
        for t in todos {
            apuntar(&mut d, "diario", t.as_bytes())?;
        }
        let bytes = d.leer("diario")?;
        for corte in 0..=bytes.len() {
            let l = leer(&bytes[..corte]);
            assert_eq!(l.buenos + l.sobran, corte as u64);
            assert!(l.apuntes.iter().zip(todos).all(|(a, b)| a == b.as_bytes()));
        }
        assert_eq!(leer(&bytes).apuntes.len(), 4);
        Ok(())
    }
}
