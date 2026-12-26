use crate::Diario;
use crate::formato::{self, Cambio, MensajeJson};
use aplicacion::{Almacen, FalloAlmacen, Mensaje};
use dominio::{Isbn, Socio, SocioId, Suceso};
use std::collections::{BTreeMap, VecDeque};
use std::path::Path;

/// Todo en memoria. Para pruebas, y como estado del almacén en disco.
#[derive(Debug, Default)]
pub struct AlmacenMemoria {
    socios: BTreeMap<SocioId, Socio>,
    pendientes: VecDeque<Mensaje>,
    ultimo: u64,
}

impl AlmacenMemoria {
    fn aplicar(&mut self, socio: Socio, mensaje: Option<Mensaje>) {
        self.socios.insert(socio.id(), socio);
        if let Some(mensaje) = mensaje {
            self.ultimo = mensaje.id;
            self.pendientes.push_back(mensaje);
        }
    }

    fn numerar(&self, suceso: Option<Suceso>) -> Option<Mensaje> {
        suceso.map(|suceso| Mensaje {
            id: self.ultimo + 1,
            suceso,
        })
    }

    fn quitar(&mut self, hasta: u64) {
        while self.pendientes.pop_front_if(|m| m.id <= hasta).is_some() {}
    }
}

impl Almacen for AlmacenMemoria {
    fn socio(&self, id: SocioId) -> Result<Option<Socio>, FalloAlmacen> {
        Ok(self.socios.get(&id).cloned())
    }

    fn quien_tiene(&self, isbn: Isbn) -> Result<Option<SocioId>, FalloAlmacen> {
        Ok(self
            .socios
            .values()
            .find(|s| s.prestamos().iter().any(|p| p.isbn == isbn))
            .map(Socio::id))
    }

    fn guardar(&mut self, socio: &Socio, suceso: Option<Suceso>) -> Result<(), FalloAlmacen> {
        self.aplicar(socio.clone(), self.numerar(suceso));
        Ok(())
    }

    fn pendientes(&self, maximo: usize) -> Result<Vec<Mensaje>, FalloAlmacen> {
        Ok(self.pendientes.iter().take(maximo).copied().collect())
    }

    fn entregado(&mut self, id: u64) -> Result<(), FalloAlmacen> {
        self.quitar(id);
        Ok(())
    }
}

/// Lo mismo, con cada cambio en un diario antes de aplicarlo.
#[derive(Debug)]
pub struct AlmacenDiario {
    diario: Diario,
    estado: AlmacenMemoria,
}

impl AlmacenDiario {
    /// Abre el almacén y lo reconstruye repitiendo todos sus cambios.
    pub fn abrir(ruta: &Path) -> Result<Self, FalloAlmacen> {
        let (diario, lineas) = Diario::abrir(ruta).map_err(fallo)?;
        let mut estado = AlmacenMemoria::default();
        for linea in lineas {
            match serde_json::from_str(&linea).map_err(fallo)? {
                Cambio::Guardado {
                    socio,
                    prestamos,
                    suceso,
                } => {
                    let socio = formato::socio(socio, prestamos).map_err(fallo)?;
                    let mensaje = suceso
                        .map(|m| {
                            Ok(Mensaje {
                                id: m.id,
                                suceso: m.suceso.try_into().map_err(fallo)?,
                            })
                        })
                        .transpose()?;
                    estado.aplicar(socio, mensaje);
                }
                Cambio::Entregado { hasta } => estado.quitar(hasta),
            }
        }
        Ok(Self { diario, estado })
    }

    fn anotar(&mut self, cambio: &Cambio) -> Result<(), FalloAlmacen> {
        let linea = serde_json::to_string(cambio).map_err(fallo)?;
        self.diario.anadir(&linea).map_err(fallo)
    }
}

fn fallo(e: impl std::error::Error + Send + Sync + 'static) -> FalloAlmacen {
    FalloAlmacen(Box::new(e))
}

impl Almacen for AlmacenDiario {
    fn socio(&self, id: SocioId) -> Result<Option<Socio>, FalloAlmacen> {
        self.estado.socio(id)
    }

    fn quien_tiene(&self, isbn: Isbn) -> Result<Option<SocioId>, FalloAlmacen> {
        self.estado.quien_tiene(isbn)
    }

    fn guardar(&mut self, socio: &Socio, suceso: Option<Suceso>) -> Result<(), FalloAlmacen> {
        let mensaje = self.estado.numerar(suceso);
        // Una sola línea: el socio y su aviso se guardan a la vez.
        self.anotar(&Cambio::Guardado {
            socio: socio.id().0,
            prestamos: socio.prestamos().iter().map(Into::into).collect(),
            suceso: mensaje.as_ref().map(MensajeJson::from),
        })?;
        self.estado.aplicar(socio.clone(), mensaje);
        Ok(())
    }

    fn pendientes(&self, maximo: usize) -> Result<Vec<Mensaje>, FalloAlmacen> {
        self.estado.pendientes(maximo)
    }

    fn entregado(&mut self, id: u64) -> Result<(), FalloAlmacen> {
        self.anotar(&Cambio::Entregado { hasta: id })?;
        self.estado.quitar(id);
        Ok(())
    }
}
