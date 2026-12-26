use dominio::{Isbn, Socio, SocioId, Suceso};
use std::error::Error;
use std::fmt;

/// Un suceso con su número. Los números van seguidos desde el 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mensaje {
    pub id: u64,
    pub suceso: Suceso,
}

/// Dónde se guarda todo.
pub trait Almacen {
    fn socio(&self, id: SocioId) -> Result<Option<Socio>, FalloAlmacen>;

    /// Quién tiene ahora ese libro.
    fn quien_tiene(&self, isbn: Isbn) -> Result<Option<SocioId>, FalloAlmacen>;

    /// Guarda el socio y apunta el suceso como pendiente de avisar.
    /// **Las dos cosas o ninguna.**
    fn guardar(&mut self, socio: &Socio, suceso: Option<Suceso>) -> Result<(), FalloAlmacen>;

    /// Los primeros mensajes que nadie ha confirmado, por orden.
    fn pendientes(&self, maximo: usize) -> Result<Vec<Mensaje>, FalloAlmacen>;

    /// Da por entregados todos los mensajes hasta `id`, incluido.
    fn entregado(&mut self, id: u64) -> Result<(), FalloAlmacen>;
}

/// A quién se le cuentan los sucesos.
pub trait Avisador {
    /// `Ok` significa que el otro lado lo ha guardado. Un mismo mensaje puede
    /// llegar más de una vez.
    fn enviar(&mut self, mensaje: &Mensaje) -> Result<(), FalloEnvio>;
}

#[derive(Debug)]
pub struct FalloAlmacen(pub Box<dyn Error + Send + Sync>);

#[derive(Debug)]
pub struct FalloEnvio(pub Box<dyn Error + Send + Sync>);

impl fmt::Display for FalloAlmacen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no se ha podido usar el almacén: {}", self.0)
    }
}

impl Error for FalloAlmacen {}

impl fmt::Display for FalloEnvio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no se ha podido avisar: {}", self.0)
    }
}

impl Error for FalloEnvio {}
