//! Reglas de un cuaderno de gastos.
//!
//! La biblioteca no lee argumentos ni imprime. Un programa pequeño:
//!
//! ```
//! use gastos::{Cuaderno, Gasto};
//!
//! let mut cuaderno = Cuaderno::nuevo();
//! let id = cuaderno.anadir("2026-12-26".parse()?, "12,50".parse()?, "comida", "Pan")?;
//! assert_eq!(id, 1);
//! assert_eq!(cuaderno.total(|_: &Gasto| true).to_string(), "12,50 €");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod almacen;
mod cuaderno;
mod dinero;
mod fecha;

pub use almacen::{ErrorAlmacen, cargar, guardar};
pub use cuaderno::{Cuaderno, ErrorGasto, Gasto};
pub use dinero::{Dinero, ErrorDinero};
pub use fecha::{ErrorFecha, Fecha, Mes};
