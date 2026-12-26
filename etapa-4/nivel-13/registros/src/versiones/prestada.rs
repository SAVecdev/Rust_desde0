use crate::{Resumen, Ruta};
use std::collections::HashMap;

/// Versión 2. No copia nada que ya esté en `texto`.
pub fn prestada(texto: &str) -> Resumen {
    let mut rutas: HashMap<&str, Ruta> = HashMap::new();
    let mut ilegibles = 0;
    for linea in texto.split('\n') {
        let linea = linea.strip_suffix('\r').unwrap_or(linea);
        if linea.is_empty() {
            continue;
        }
        match campos(linea) {
            Some((ruta, estado, bytes, micros)) => {
                rutas.entry(ruta).or_default().anotar(estado, bytes, micros);
            }
            None => ilegibles += 1,
        }
    }
    Resumen {
        rutas: rutas.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        ilegibles,
    }
}

fn campos(linea: &str) -> Option<(&str, u16, u32, u32)> {
    let mut partes = linea.split(' ');
    let _metodo = partes.next()?;
    let ruta = partes.next()?;
    let estado = numero(partes.next()?).filter(|e| *e <= 999)?;
    let bytes = numero(partes.next()?)?;
    let micros = numero(partes.next()?)?;
    partes
        .next()
        .is_none()
        .then_some((ruta, estado as u16, bytes, micros))
}

fn numero(texto: &str) -> Option<u32> {
    if texto.starts_with('+') {
        return None;
    }
    texto.parse().ok()
}
