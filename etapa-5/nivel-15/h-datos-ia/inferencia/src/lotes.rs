//! Junta las peticiones que llegan casi a la vez y las calcula de un golpe.
use crate::cifras::PIXELES;
use crate::modelo::{Modelo, Respuesta};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, TrySendError, sync_channel};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

pub struct Ajustes {
    /// Cuántas caben en un lote.
    pub lote: usize,
    /// Cuánto se espera a que se llene.
    pub espera: Duration,
    /// Cuántas pueden hacer cola. A partir de ahí se dice que no.
    pub cola: usize,
}

struct Encargo {
    dibujo: Vec<f32>,
    contestar: oneshot::Sender<Respuesta>,
}

#[derive(Clone)]
pub struct Cola(SyncSender<Encargo>);

#[derive(Debug, PartialEq)]
pub enum Fallo {
    Llena,
    Rota,
}

impl Cola {
    pub fn abrir(modelo: Modelo, ajustes: Ajustes) -> Self {
        let (mandar, recibir) = sync_channel(ajustes.cola);
        // Un hilo normal: calcular ocupa el procesador y no debe parar a Tokio.
        std::thread::spawn(move || trabajar(&modelo, &recibir, &ajustes));
        Cola(mandar)
    }

    pub async fn pedir(&self, dibujo: Vec<f32>) -> Result<Respuesta, Fallo> {
        let (contestar, respuesta) = oneshot::channel();
        self.0
            .try_send(Encargo { dibujo, contestar })
            .map_err(|e| match e {
                TrySendError::Full(_) => Fallo::Llena,
                TrySendError::Disconnected(_) => Fallo::Rota,
            })?;
        respuesta.await.map_err(|_| Fallo::Rota)
    }
}

fn trabajar(modelo: &Modelo, recibir: &Receiver<Encargo>, ajustes: &Ajustes) {
    while let Ok(primero) = recibir.recv() {
        let limite = Instant::now() + ajustes.espera;
        let mut lote = vec![primero];
        while lote.len() < ajustes.lote {
            match recibir.recv_timeout(limite.saturating_duration_since(Instant::now())) {
                Ok(otro) => lote.push(otro),
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => break,
            }
        }
        // Quien se ha cansado de esperar ya no necesita respuesta.
        lote.retain(|e| !e.contestar.is_closed());
        let mut dibujos = Vec::with_capacity(lote.len() * PIXELES);
        lote.iter().for_each(|e| dibujos.extend(&e.dibujo));
        match modelo.clasificar(&dibujos) {
            Ok(respuestas) => {
                for (encargo, r) in lote.into_iter().zip(respuestas) {
                    let _ = encargo.contestar.send(r);
                }
            }
            Err(e) => eprintln!("el lote ha fallado: {e}"), // los que esperan reciben `Rota`
        }
    }
}
