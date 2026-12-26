//! Las reglas de la biblioteca, sin saber nada de archivos ni de red.

mod socio;
mod valores;

pub use socio::{Negativa, Prestamo, Socio, Suceso};
pub use valores::{Dia, Isbn, IsbnIncorrecto, SocioId};
