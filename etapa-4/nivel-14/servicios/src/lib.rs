//! Los dos servicios. No saben si viven en el mismo proceso.

mod avisos;
mod prestamos;

pub use avisos::Avisos;
pub use prestamos::{hoy, repartir_siempre, responder};
