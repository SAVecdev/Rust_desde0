use crate::{Resumen, Ruta};
use memchr::memchr;
use rustc_hash::FxHashMap;

/// Versión 3. Trabaja con bytes, busca con SIMD y resume las claves con una
/// función más barata.
pub fn bytes(texto: &str) -> Resumen {
    Parcial::de(texto).terminar()
}

/// Un resumen a medio hacer. Sus claves apuntan al texto.
#[derive(Default)]
pub(super) struct Parcial<'a> {
    rutas: FxHashMap<&'a str, Ruta>,
    ilegibles: u64,
}

impl<'a> Parcial<'a> {
    pub(super) fn de(texto: &'a str) -> Self {
        let mut parcial = Self::default();
        let mut resto = texto;
        while !resto.is_empty() {
            let fin = memchr(b'\n', resto.as_bytes()).unwrap_or(resto.len());
            parcial.linea(&resto[..fin]);
            resto = resto.get(fin + 1..).unwrap_or("");
        }
        parcial
    }

    fn linea(&mut self, linea: &'a str) {
        let linea = linea.strip_suffix('\r').unwrap_or(linea);
        if linea.is_empty() {
            return;
        }
        match campos(linea) {
            Some((ruta, estado, bytes, micros)) => {
                self.rutas
                    .entry(ruta)
                    .or_default()
                    .anotar(estado, bytes, micros);
            }
            None => self.ilegibles += 1,
        }
    }

    pub(super) fn unir(&mut self, otro: Self) {
        for (ruta, datos) in otro.rutas {
            self.rutas.entry(ruta).or_default().unir(&datos);
        }
        self.ilegibles += otro.ilegibles;
    }

    pub(super) fn terminar(self) -> Resumen {
        Resumen {
            rutas: self
                .rutas
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            ilegibles: self.ilegibles,
        }
    }
}

fn campos(linea: &str) -> Option<(&str, u16, u32, u32)> {
    let (_metodo, resto) = partir(linea)?;
    let (ruta, resto) = partir(resto)?;
    let mut resto = resto.as_bytes();
    let estado = numero(&mut resto, b' ').filter(|e| *e <= 999)?;
    let bytes = numero(&mut resto, b' ')?;
    // El último llega hasta el final de la línea.
    let micros = ultimo(resto)?;
    Some((ruta, estado as u16, bytes, micros))
}

fn partir(texto: &str) -> Option<(&str, &str)> {
    let i = texto.bytes().position(|b| b == b' ')?;
    Some((&texto[..i], &texto[i + 1..]))
}

/// Lee cifras hasta el separador y lo consume. Todo en una pasada.
fn numero(resto: &mut &[u8], separador: u8) -> Option<u32> {
    let mut valor = 0_u32;
    for (i, &b) in resto.iter().enumerate() {
        if b == separador {
            *resto = &resto[i + 1..];
            return (i > 0).then_some(valor);
        }
        valor = anadir_cifra(valor, b)?;
    }
    None
}

fn ultimo(resto: &[u8]) -> Option<u32> {
    if resto.is_empty() {
        return None;
    }
    resto.iter().try_fold(0, |valor, b| anadir_cifra(valor, *b))
}

fn anadir_cifra(valor: u32, b: u8) -> Option<u32> {
    let cifra = b.wrapping_sub(b'0');
    if cifra > 9 {
        return None;
    }
    valor.checked_mul(10)?.checked_add(u32::from(cifra))
}
