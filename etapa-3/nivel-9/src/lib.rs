//! Una cola de trabajos en memoria.
//!
//! Atiende antes lo más urgente, limita cuántos trabajos van a la vez, repite
//! los que fallan por algo pasajero y, al apagarse, devuelve los que no ha hecho.
//!
//! ```
//! use cola::{Cola, Ejecutor, Fallo, Reglas, Trabajo};
//!
//! struct Saludar;
//!
//! impl Ejecutor for Saludar {
//!     async fn ejecutar(&self, trabajo: &Trabajo) -> Result<(), Fallo> {
//!         println!("Hola, {}", trabajo.nombre);
//!         Ok(())
//!     }
//! }
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() {
//! let cola = Cola::abrir(Saludar, Reglas::default(), Vec::new());
//! cola.encargar("Ana", 5).await.unwrap();
//! let informe = cola.terminar().await;
//! assert_eq!(informe.hechos, [1]);
//! # }
//! ```

mod encargado;
mod trabajo;

use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

pub use encargado::Informe;
pub use trabajo::{Ejecutor, Fallo, Reglas, Trabajo};

/// La cola ya no acepta trabajos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("la cola está cerrada")]
pub struct Cerrada;

/// La ventanilla: recibe encargos y sabe cerrar.
pub struct Cola {
    entrada: mpsc::Sender<Trabajo>,
    siguiente: AtomicU64,
    apagar: CancellationToken,
    encargado: JoinHandle<Informe>,
}

impl Cola {
    /// Abre una cola con los trabajos que quedaron pendientes de otra vez.
    ///
    /// Hay que llamarla desde dentro de un ejecutor de Tokio.
    pub fn abrir(ejecutor: impl Ejecutor, reglas: Reglas, pendientes: Vec<Trabajo>) -> Self {
        let siguiente = pendientes.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        let (entrada, salida) = mpsc::channel(1);
        let apagar = CancellationToken::new();
        let encargado =
            encargado::Encargado::nuevo(ejecutor, reglas, pendientes, salida, apagar.clone());
        Self {
            entrada,
            siguiente: AtomicU64::new(siguiente),
            apagar,
            encargado: tokio::spawn(encargado.dirigir()),
        }
    }

    /// Encarga un trabajo y devuelve su número. Un 9 es más urgente que un 1.
    ///
    /// Si la cola está llena, espera a que haya sitio.
    ///
    /// # Errors
    ///
    /// Falla si la cola se ha cerrado.
    pub async fn encargar(&self, nombre: &str, prioridad: u8) -> Result<u64, Cerrada> {
        let sitio = self.entrada.reserve().await.map_err(|_| Cerrada)?;
        let id = self.siguiente.fetch_add(1, Ordering::Relaxed);
        sitio.send(Trabajo {
            id,
            prioridad,
            nombre: nombre.to_string(),
            intentos: 0,
        });
        Ok(id)
    }

    /// No acepta más, hace todo lo pendiente y cuenta cómo ha ido.
    pub async fn terminar(self) -> Informe {
        drop(self.entrada);
        self.encargado.await.expect("el encargado no falla")
    }

    /// Un mando a distancia: al cancelarlo, la cola se apaga aunque otra parte
    /// del programa esté esperando en [`Cola::terminar`].
    pub fn apagador(&self) -> CancellationToken {
        self.apagar.clone()
    }

    /// No empieza nada más. Da un plazo a lo que está en marcha y devuelve el
    /// resto como pendiente.
    pub async fn apagar(self) -> Informe {
        self.apagar.cancel();
        self.encargado.await.expect("el encargado no falla")
    }
}
