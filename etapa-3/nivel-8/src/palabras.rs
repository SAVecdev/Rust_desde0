use std::collections::{BTreeMap, HashMap};

/// En qué archivos sale cada palabra y cuántas veces.
///
/// Los archivos se identifican por su posición en la lista, no por su nombre.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Indice {
    palabras: HashMap<String, BTreeMap<usize, u64>>,
}

impl Indice {
    /// Apunta todas las palabras de un texto. No distingue mayúsculas.
    pub fn anadir(&mut self, archivo: usize, texto: &str) {
        for palabra in texto.split(|c: char| !c.is_alphanumeric()) {
            if palabra.is_empty() {
                continue;
            }
            *self
                .palabras
                .entry(palabra.to_lowercase())
                .or_default()
                .entry(archivo)
                .or_default() += 1;
        }
    }

    /// Junta otro índice con este. El orden en que se unan no importa.
    pub fn unir(&mut self, otro: Self) {
        for (palabra, archivos) in otro.palabras {
            let mias = self.palabras.entry(palabra).or_default();
            for (archivo, veces) in archivos {
                *mias.entry(archivo).or_default() += veces;
            }
        }
    }

    /// Archivos donde sale una palabra, con las veces, en orden de archivo.
    pub fn buscar(&self, palabra: &str) -> Vec<(usize, u64)> {
        self.palabras
            .get(&palabra.to_lowercase())
            .map(|archivos| archivos.iter().map(|(a, v)| (*a, *v)).collect())
            .unwrap_or_default()
    }

    /// Cuántas palabras distintas hay.
    pub fn distintas(&self) -> usize {
        self.palabras.len()
    }

    /// Cuántas palabras hay en total.
    pub fn total(&self) -> u64 {
        self.palabras.values().flat_map(BTreeMap::values).sum()
    }
}
