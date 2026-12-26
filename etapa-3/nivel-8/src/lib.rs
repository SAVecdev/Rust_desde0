//! Índice de palabras de una carpeta.
//!
//! La biblioteca no imprime ni lee argumentos. Reparte los archivos entre
//! varios hilos y promete que el resultado es el mismo que con uno solo.
//!
//! ```
//! use indice::Indice;
//!
//! let mut indice = Indice::default();
//! indice.anadir(0, "El gato y el perro");
//! indice.anadir(1, "Un gato");
//! assert_eq!(indice.buscar("GATO"), [(0, 1), (1, 1)]);
//! ```

mod carpeta;
mod palabras;
mod paralelo;

pub use carpeta::listar;
pub use palabras::Indice;
pub use paralelo::{Informe, indexar, indexar_en_orden};
