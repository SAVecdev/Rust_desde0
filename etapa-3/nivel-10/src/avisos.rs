use crate::Estado;
use axum::extract::State;
use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use futures::{Stream, StreamExt};
use serde::Serialize;
use tokio_stream::wrappers::BroadcastStream;

/// Un libro acaba de volver.
#[derive(Debug, Clone, Serialize)]
pub struct Aviso {
    pub libro_id: i64,
}

pub async fn escuchar(
    State(estado): State<Estado>,
) -> Sse<impl Stream<Item = Result<Event, axum::Error>>> {
    let avisos = BroadcastStream::new(estado.avisos.subscribe())
        // Quien se quede atrás pierde avisos viejos y sigue con los nuevos.
        .filter_map(|aviso| async move { aviso.ok() })
        .map(|aviso| Event::default().event("disponible").json_data(aviso))
        .take_until(estado.parar.cancelled_owned());
    Sse::new(avisos).keep_alive(KeepAlive::default())
}
