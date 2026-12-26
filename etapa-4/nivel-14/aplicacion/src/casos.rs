use crate::{Almacen, Avisador, FalloAlmacen, FalloEnvio};
use dominio::{Dia, Isbn, Negativa, Socio, SocioId, Suceso};
use std::fmt;

/// Por qué no se ha hecho lo que se pedía.
#[derive(Debug)]
pub enum Error {
    /// Las reglas dicen que no. Repetirlo no sirve de nada.
    Negativa(Negativa),
    NoExiste(SocioId),
    YaExiste(SocioId),
    LoTieneOtro,
    /// Un problema nuestro. Puede que más tarde funcione.
    Almacen(FalloAlmacen),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Negativa(n) => write!(f, "{n}"),
            Self::NoExiste(id) => write!(f, "no existe el {id}"),
            Self::YaExiste(id) => write!(f, "ya existe el {id}"),
            Self::LoTieneOtro => f.write_str("ese libro lo tiene otra persona"),
            Self::Almacen(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<Negativa> for Error {
    fn from(n: Negativa) -> Self {
        Self::Negativa(n)
    }
}

impl From<FalloAlmacen> for Error {
    fn from(e: FalloAlmacen) -> Self {
        Self::Almacen(e)
    }
}

/// Todo lo que se le puede pedir a la biblioteca.
#[derive(Debug)]
pub struct Biblioteca<A> {
    almacen: A,
}

impl<A: Almacen> Biblioteca<A> {
    pub fn nueva(almacen: A) -> Self {
        Self { almacen }
    }

    pub fn alta(&mut self, id: SocioId) -> Result<(), Error> {
        if self.almacen.socio(id)?.is_some() {
            return Err(Error::YaExiste(id));
        }
        self.almacen.guardar(&Socio::nuevo(id), None)?;
        Ok(())
    }

    pub fn prestar(&mut self, id: SocioId, isbn: Isbn, hoy: Dia) -> Result<Suceso, Error> {
        // Hay un ejemplar de cada libro. Nadie puede llevárselo entre esta
        // pregunta y el guardado porque `&mut self` es exclusivo.
        if self
            .almacen
            .quien_tiene(isbn)?
            .is_some_and(|otro| otro != id)
        {
            return Err(Error::LoTieneOtro);
        }
        self.cambiar(id, |socio| socio.prestar(isbn, hoy))
    }

    pub fn renovar(&mut self, id: SocioId, isbn: Isbn, hoy: Dia) -> Result<Suceso, Error> {
        self.cambiar(id, |socio| socio.renovar(isbn, hoy))
    }

    pub fn devolver(&mut self, id: SocioId, isbn: Isbn, hoy: Dia) -> Result<Suceso, Error> {
        self.cambiar(id, |socio| socio.devolver(isbn, hoy))
    }

    pub fn socio(&self, id: SocioId) -> Result<Socio, Error> {
        self.almacen.socio(id)?.ok_or(Error::NoExiste(id))
    }

    /// Cargar, decidir y guardar. Todos los cambios pasan por aquí.
    fn cambiar(
        &mut self,
        id: SocioId,
        accion: impl FnOnce(&mut Socio) -> Result<Suceso, Negativa>,
    ) -> Result<Suceso, Error> {
        let mut socio = self.socio(id)?;
        let suceso = accion(&mut socio)?;
        self.almacen.guardar(&socio, Some(suceso))?;
        Ok(suceso)
    }

    /// Intenta entregar los avisos pendientes, por orden, y dice cuántos ha
    /// entregado. Al primer fallo se detiene: lo que falta sigue pendiente.
    pub fn repartir(&mut self, avisador: &mut dyn Avisador) -> Result<usize, Reparto> {
        let pendientes = self.almacen.pendientes(100).map_err(Reparto::Almacen)?;
        for mensaje in &pendientes {
            avisador.enviar(mensaje).map_err(Reparto::Envio)?;
            // Si se cae justo aquí, el mensaje se enviará otra vez.
            self.almacen
                .entregado(mensaje.id)
                .map_err(Reparto::Almacen)?;
        }
        Ok(pendientes.len())
    }

    /// El almacén, para quien necesite leerlo directamente.
    pub fn almacen(&self) -> &A {
        &self.almacen
    }

    pub fn almacen_mut(&mut self) -> &mut A {
        &mut self.almacen
    }
}

/// Por qué se ha detenido un reparto.
#[derive(Debug)]
pub enum Reparto {
    Almacen(FalloAlmacen),
    Envio(FalloEnvio),
}
