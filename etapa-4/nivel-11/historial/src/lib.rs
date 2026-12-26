#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

// La macro escribe rutas como `::historial::Rango`. Este alias permite
// usarla también dentro del propio crate.
extern crate self as historial;

mod anillo;
mod iterar;
mod resumen;

pub use anillo::Historial;
pub use historial_derive::Resumir;
pub use iterar::{IntoIter, Iter};
pub use resumen::{Acumulador, Magnitud, Rango, Resumir};
