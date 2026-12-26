//! El jefe guarda el secreto y nunca mira los datos ajenos por sí mismo.
use crate::paredes;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy)]
pub struct Limites {
    pub tiempo: Duration,
    pub memoria: u64,
    pub respuesta: u64,
}

impl Default for Limites {
    fn default() -> Self {
        Limites {
            tiempo: Duration::from_secs(2),
            memoria: 128 << 20,
            respuesta: 4096,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Final {
    Bien(String),
    /// Tardaba demasiado y lo hemos parado.
    SinTiempo,
    /// Se ha caído, o el sistema lo ha echado.
    Caido,
    /// Contestó algo que no es una respuesta aceptable.
    Raro,
}

/// Pone a un obrero nuevo a leer `datos`. Pase lo que pase, el jefe sigue.
pub fn encargar(obrero: &Path, datos: &[u8], limites: Limites) -> io::Result<Final> {
    let mut orden = Command::new(obrero);
    orden
        .arg("obrero")
        .arg(limites.memoria.to_string())
        .env_clear() // nada de claves heredadas
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    // En Windows algunos programas no arrancan sin esta, y no es secreta.
    if let Some(raiz) = std::env::var_os("SystemRoot") {
        orden.env("SystemRoot", raiz);
    }
    let empieza = Instant::now();
    let mut hijo = orden.spawn()?;
    // Hasta que se cierre la entrada no ha leído nada: está esperando.
    let _jaula = paredes::por_fuera(&hijo, limites.memoria).inspect_err(|_| {
        let _ = hijo.kill();
    })?;

    let mut entrada = hijo.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let salida = hijo.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let datos = datos.to_vec();
    // En hilos aparte: si el obrero no lee o no calla, no nos para a nosotros.
    thread::spawn(move || {
        let _ = entrada.write_all(&datos);
    });
    let (dejar, recoger) = mpsc::channel();
    thread::spawn(move || {
        let mut b = Vec::new();
        let r = salida.take(limites.respuesta + 1).read_to_end(&mut b);
        let _ = dejar.send(r.map(|_| b));
    });

    let respuesta = recoger.recv_timeout(limites.tiempo.saturating_sub(empieza.elapsed()));
    let respuesta = match respuesta {
        Ok(Ok(b)) if b.len() as u64 <= limites.respuesta => b,
        otra => {
            hijo.kill()?;
            hijo.wait()?;
            let tarde = matches!(otra, Err(mpsc::RecvTimeoutError::Timeout));
            return Ok(if tarde { Final::SinTiempo } else { Final::Raro });
        }
    };
    // Ha cerrado la salida. Si aun así no termina, no lo esperamos.
    while hijo.try_wait()?.is_none() {
        if empieza.elapsed() > limites.tiempo {
            hijo.kill()?;
            hijo.wait()?;
            return Ok(Final::SinTiempo);
        }
        thread::sleep(Duration::from_millis(2));
    }
    if !hijo.wait()?.success() {
        return Ok(Final::Caido);
    }
    // La respuesta también son datos de fuera: se comprueba.
    Ok(match String::from_utf8(respuesta) {
        Ok(t) if !t.chars().any(char::is_control) => Final::Bien(t),
        _ => Final::Raro,
    })
}
