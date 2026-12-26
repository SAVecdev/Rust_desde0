//! El servicio de préstamos, que avisa por la red.
//!
//! `prestamos ARCHIVO DIRECCIÓN DIRECCIÓN_DE_AVISOS`

use adaptadores::{AlmacenDiario, ClienteAvisos, servir};
use aplicacion::Biblioteca;
use servicios::{hoy, repartir_siempre, responder};
use std::error::Error;
use std::net::TcpListener;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;
use std::{env, thread};

fn main() -> Result<(), Box<dyn Error>> {
    let argumentos: Vec<String> = env::args().skip(1).collect();
    let [archivo, propia, avisos] = &argumentos[..] else {
        return Err("uso: prestamos ARCHIVO DIRECCIÓN DIRECCIÓN_DE_AVISOS".into());
    };
    let biblioteca = Mutex::new(Biblioteca::nueva(AlmacenDiario::abrir(Path::new(archivo))?));
    let mut avisador = ClienteAvisos {
        direccion: avisos.parse()?,
    };
    let oyente = TcpListener::bind(propia)?;
    println!("prestamos en {}", oyente.local_addr()?);
    thread::scope(|s| {
        s.spawn(|| repartir_siempre(&biblioteca, &mut avisador, Duration::from_millis(100)));
        servir(&oyente, |p| responder(&biblioteca, hoy(), &p))
    })?;
    Ok(())
}
