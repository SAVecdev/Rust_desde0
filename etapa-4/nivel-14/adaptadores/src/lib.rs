//! Lo que conecta la aplicación con el mundo.

mod almacen;
mod diario;
mod formato;
mod red;

pub use almacen::{AlmacenDiario, AlmacenMemoria};
pub use diario::Diario;
pub use formato::{MensajeJson, NoSeEntiende, SucesoJson};
pub use red::{ClienteAvisos, pedir, servir};
