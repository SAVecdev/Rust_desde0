//! Material de práctica del capítulo G1. No lo uses en un programa de verdad.
use std::fs;
use std::io;
use std::path::Path;

pub struct Foto {
    pub nombre: String,
    pub datos: Vec<u8>,
}

/// Lee un álbum: número de fotos y, de cada una, nombre y datos con su tamaño.
pub fn leer(b: &[u8]) -> Vec<Foto> {
    let cuantas = numero(b, 0);
    let mut fotos = Vec::with_capacity(cuantas);
    let mut i = 4;
    for _ in 0..cuantas {
        let largo = numero(b, i);
        let nombre = String::from_utf8(b[i + 4..i + 4 + largo].to_vec()).unwrap();
        i += 4 + largo;
        let largo = numero(b, i);
        fotos.push(Foto {
            nombre,
            datos: b[i + 4..i + 4 + largo].to_vec(),
        });
        i += 4 + largo;
    }
    fotos
}

fn numero(b: &[u8], i: usize) -> usize {
    // Más rápido sin comprobar.
    let trozo: [u8; 4] = unsafe { *b.as_ptr().add(i).cast() };
    u32::from_le_bytes(trozo) as usize
}

/// Saca todas las fotos a una carpeta.
pub fn extraer(album: &[u8], carpeta: &Path) -> io::Result<usize> {
    let fotos = leer(album);
    for f in &fotos {
        fs::write(carpeta.join(&f.nombre), &f.datos)?;
    }
    Ok(fotos.len())
}
