//! El servicio de avisos.
//!
//! `avisos ARCHIVO DIRECCIÓN`

use adaptadores::servir;
use servicios::Avisos;
use std::env;
use std::error::Error;
use std::net::TcpListener;
use std::path::Path;
use std::sync::Mutex;

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let argumentos: Vec<String> = env::args().skip(1).collect();
    let [archivo, propia] = &argumentos[..] else {
        return Err("uso: avisos ARCHIVO DIRECCIÓN".into());
    };
    let avisos = Mutex::new(Avisos::abrir(Path::new(archivo))?);
    let oyente = TcpListener::bind(propia)?;
    println!("avisos en {}", oyente.local_addr()?);
    servir(&oyente, |p| {
        avisos
            .lock()
            .expect("ningún hilo entra en pánico con ellos")
            .responder(p)
    })?;
    Ok(())
}
