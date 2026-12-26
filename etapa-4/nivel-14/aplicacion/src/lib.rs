//! Lo que se puede pedir a la biblioteca, y los enchufes que necesita.

mod casos;
mod cortacircuitos;
mod puertos;

pub use casos::{Biblioteca, Error, Reparto};
pub use cortacircuitos::{Cortacircuitos, Estado};
pub use puertos::{Almacen, Avisador, FalloAlmacen, FalloEnvio, Mensaje};
