//! Las piezas de `concha`, un intérprete de órdenes pequeño.

mod analisis;
mod ejecucion;
mod sesion;
mod tareas;

pub use analisis::{ErrorSintaxis, Linea, Orden, Salida, analizar};
pub use ejecucion::{Fallo, lanzar};
pub use sesion::{Sesion, Siguiente};
pub use tareas::{Tarea, Tareas};
