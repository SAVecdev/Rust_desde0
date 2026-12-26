//! Resume un registro de peticiones web. El mismo trabajo, hecho de varias
//! maneras cada vez más rápidas, y todas con el mismo resultado.
//!
//! Cada línea tiene cinco campos separados por un espacio:
//!
//! ```text
//! GET /libros/42 200 1532 870
//! método ruta estado bytes microsegundos
//! ```

mod datos;
mod versiones;

pub use datos::{escribir_informe, generar};
pub use versiones::{bytes, paralela, prestada, sencilla};

use std::collections::BTreeMap;

/// Lo que ha pasado con una ruta.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ruta {
    pub peticiones: u64,
    /// Las que terminaron con un estado de 500 o más.
    pub errores: u64,
    pub bytes: u64,
    /// La petición más lenta, en microsegundos.
    pub maximo: u32,
}

impl Ruta {
    fn anotar(&mut self, estado: u16, bytes: u32, micros: u32) {
        self.peticiones += 1;
        self.errores += u64::from(estado >= 500);
        self.bytes += u64::from(bytes);
        self.maximo = self.maximo.max(micros);
    }

    fn unir(&mut self, otra: &Self) {
        self.peticiones += otra.peticiones;
        self.errores += otra.errores;
        self.bytes += otra.bytes;
        self.maximo = self.maximo.max(otra.maximo);
    }
}

/// El resultado de analizar un registro.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resumen {
    pub rutas: BTreeMap<String, Ruta>,
    /// Líneas que no se han entendido. Las vacías no cuentan.
    pub ilegibles: u64,
}
