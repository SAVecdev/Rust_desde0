use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Algo que hay que hacer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trabajo {
    pub id: u64,
    pub prioridad: u8,
    pub nombre: String,
    /// Cuántas veces se ha intentado ya.
    pub intentos: u32,
}

/// Por qué no ha salido bien.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Fallo {
    /// Puede que luego funcione: merece la pena repetir.
    #[error("{0}")]
    Temporal(String),
    /// Repetirlo daría lo mismo.
    #[error("{0}")]
    Definitivo(String),
}

/// Quien sabe hacer los trabajos.
///
/// Un mismo trabajo puede ejecutarse más de una vez, así que repetirlo no
/// debe causar daño.
pub trait Ejecutor: Send + Sync + 'static {
    fn ejecutar(&self, trabajo: &Trabajo) -> impl Future<Output = Result<(), Fallo>> + Send;
}

/// Los límites de la cola.
#[derive(Debug, Clone)]
pub struct Reglas {
    /// Trabajos en marcha a la vez.
    pub a_la_vez: usize,
    /// Trabajos esperando. A partir de ahí, `encargar` espera.
    pub capacidad: usize,
    /// Lo máximo que puede durar un intento.
    pub plazo: Duration,
    /// Intentos antes de darse por vencido.
    pub intentos: u32,
    /// Espera tras el primer fallo. Se dobla en cada uno.
    pub espera: Duration,
    /// Tope de esa espera.
    pub espera_maxima: Duration,
    /// Lo que se espera a lo que está en marcha al apagar.
    pub gracia: Duration,
}

impl Default for Reglas {
    fn default() -> Self {
        Self {
            a_la_vez: 4,
            capacidad: 1000,
            plazo: Duration::from_secs(10),
            intentos: 5,
            espera: Duration::from_millis(200),
            espera_maxima: Duration::from_secs(30),
            gracia: Duration::from_secs(5),
        }
    }
}

impl Reglas {
    /// Cuánto se espera después del intento número `intentos`.
    pub fn espera_tras(&self, intentos: u32) -> Duration {
        let doblar = 2_u32.saturating_pow(intentos.saturating_sub(1));
        self.espera.saturating_mul(doblar).min(self.espera_maxima)
    }
}
