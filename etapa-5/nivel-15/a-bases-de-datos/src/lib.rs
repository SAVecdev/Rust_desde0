//! Una base de datos pequeña, escrita para entenderla entera.
//!
//! - [`pagina`], [`cache`]: el disco visto como un cuaderno de hojas iguales.
//! - [`arbol`], [`tabla`]: dos formas de encontrar una clave.
//! - [`disco`], [`diario`]: escribir sin perder nada en un corte.
//! - [`base`]: transacciones y recuperación.
//! - [`consulta`]: del texto de una pregunta a su respuesta.

pub mod arbol;
pub mod base;
pub mod cache;
pub mod consulta;
pub mod diario;
pub mod disco;
pub mod pagina;
pub mod suma;
pub mod tabla;
