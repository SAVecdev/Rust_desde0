use crate::{Resumen, Ruta};

/// Versión 1. La referencia: clara, y define qué es correcto.
pub fn sencilla(texto: &str) -> Resumen {
    let mut resumen = Resumen::default();
    let lineas: Vec<String> = texto.split('\n').map(String::from).collect();
    for linea in lineas {
        let linea = linea.strip_suffix('\r').unwrap_or(&linea).to_string();
        if linea.is_empty() {
            continue;
        }
        let campos: Vec<String> = linea.split(' ').map(String::from).collect();
        let [_metodo, ruta, estado, bytes, micros] = &campos[..] else {
            resumen.ilegibles += 1;
            continue;
        };
        match (numero(estado), numero(bytes), numero(micros)) {
            (Some(estado @ 0..=999), Some(bytes), Some(micros)) => resumen
                .rutas
                .entry(ruta.clone())
                .or_insert_with(Ruta::default)
                .anotar(estado as u16, bytes, micros),
            _ => resumen.ilegibles += 1,
        }
    }
    resumen
}

/// Solo cifras, y que quepa. `parse` admitiría además un signo `+`.
fn numero(texto: &str) -> Option<u32> {
    if texto.starts_with('+') {
        return None;
    }
    texto.parse().ok()
}
