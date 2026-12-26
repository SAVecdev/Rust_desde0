//! Nuez: un lenguaje pequeño, del texto al procesador.
//!
//! ```text
//! texto → lexico → sintaxis → tipos → ri → optimiza → maquina
//!                                                   ↘ nativo
//! ```
pub mod error;
pub mod lexico;
pub mod maquina;
pub mod nativo;
pub mod optimiza;
pub mod ri;
pub mod sintaxis;
pub mod tipos;

use error::Error;

/// Del texto a la representación intermedia, sin optimizar.
pub fn analizar(texto: &str) -> Result<ri::Modulo, Vec<Error>> {
    let programa = sintaxis::leer(texto)?;
    let tipos = tipos::comprobar(&programa)?;
    Ok(ri::bajar(&programa, &tipos))
}
