//! Un protocolo mínimo: una línea de JSON por petición y otra de respuesta.

use crate::MensajeJson;
use aplicacion::{Avisador, FalloEnvio, Mensaje};
use serde_json::Value;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::thread;
use std::time::Duration;

const LINEA_MAXIMA: u64 = 64 * 1024;
const CONEXIONES_MAXIMAS: usize = 64;
const PACIENCIA: Duration = Duration::from_secs(5);

/// Atiende conexiones para siempre, cada una en su hilo.
///
/// Con demasiadas a la vez, cierra las nuevas en lugar de aceptarlas.
pub fn servir(oyente: &TcpListener, responder: impl Fn(Value) -> Value + Sync) -> io::Result<()> {
    let abiertas = AtomicUsize::new(0);
    thread::scope(|s| {
        for canal in oyente.incoming() {
            // Un cliente que se va antes de tiempo no es motivo para parar.
            let Ok(canal) = canal else { continue };
            if abiertas.fetch_add(1, Relaxed) >= CONEXIONES_MAXIMAS {
                abiertas.fetch_sub(1, Relaxed);
                continue;
            }
            let (abiertas, responder) = (&abiertas, &responder);
            s.spawn(move || {
                // Si la conversación falla, se corta. El cliente lo notará.
                let _ = conversar(&canal, responder);
                abiertas.fetch_sub(1, Relaxed);
            });
        }
        Ok(())
    })
}

fn conversar(canal: &TcpStream, responder: &dyn Fn(Value) -> Value) -> io::Result<()> {
    canal.set_read_timeout(Some(Duration::from_secs(60)))?;
    canal.set_write_timeout(Some(PACIENCIA))?;
    let mut lector = BufReader::new(canal);
    while let Some(linea) = leer_linea(&mut lector)? {
        let respuesta = match serde_json::from_str(&linea) {
            Ok(peticion) => responder(peticion),
            Err(e) => serde_json::json!({ "error": format!("JSON incorrecto: {e}") }),
        };
        escribir_linea(canal, &respuesta)?;
    }
    Ok(())
}

/// `None` si el otro lado ha terminado.
fn leer_linea(lector: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut linea = String::new();
    let leidos = lector.take(LINEA_MAXIMA).read_line(&mut linea)?;
    if leidos == 0 {
        return Ok(None);
    }
    if !linea.ends_with('\n') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "línea cortada o demasiado larga",
        ));
    }
    Ok(Some(linea))
}

fn escribir_linea(mut canal: &TcpStream, valor: &Value) -> io::Result<()> {
    canal.write_all(format!("{valor}\n").as_bytes())
}

/// Una petición y su respuesta, con límite de tiempo.
pub fn pedir(direccion: SocketAddr, peticion: &Value) -> io::Result<Value> {
    let canal = TcpStream::connect_timeout(&direccion, PACIENCIA)?;
    canal.set_read_timeout(Some(PACIENCIA))?;
    canal.set_write_timeout(Some(PACIENCIA))?;
    escribir_linea(&canal, peticion)?;
    let linea = leer_linea(&mut BufReader::new(&canal))?
        .ok_or_else(|| io::Error::from(io::ErrorKind::UnexpectedEof))?;
    serde_json::from_str(&linea).map_err(io::Error::other)
}

/// Entrega los avisos a otro proceso.
#[derive(Debug, Clone, Copy)]
pub struct ClienteAvisos {
    pub direccion: SocketAddr,
}

impl Avisador for ClienteAvisos {
    fn enviar(&mut self, mensaje: &Mensaje) -> Result<(), FalloEnvio> {
        let fallo = |e: io::Error| FalloEnvio(Box::new(e));
        let peticion = serde_json::to_value(MensajeJson::from(mensaje))
            .map_err(io::Error::other)
            .map_err(fallo)?;
        let respuesta = pedir(self.direccion, &peticion).map_err(fallo)?;
        match respuesta["error"].as_str() {
            None => Ok(()),
            Some(e) => Err(FalloEnvio(e.into())),
        }
    }
}
