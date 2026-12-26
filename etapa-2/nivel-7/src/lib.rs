//! Busca el mejor camino en una red de estaciones.
//!
//! ```
//! use rutas::{Criterio, Red};
//!
//! let red: Red = "Sol ; Luna ; 5\nLuna ; Mar ; 2\nSol ; Mar ; 9".parse()?;
//! let ruta = red.ruta("Sol", "Mar", Criterio::Minutos)?.unwrap();
//! assert_eq!(ruta.paradas, ["Sol", "Luna", "Mar"]);
//! assert_eq!(ruta.minutos, 7);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod busqueda;
mod red;

pub use busqueda::{Criterio, Desconocida, Ruta};
pub use red::{ErrorRed, Motivo, Red};
