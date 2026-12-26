//! Los dos servicios en un solo programa.
//!
//! `biblioteca CARPETA DIRECCIÓN`

use adaptadores::{AlmacenDiario, servir};
use aplicacion::Biblioteca;
use servicios::{Avisos, hoy, responder};
use std::error::Error;
use std::net::TcpListener;
use std::path::Path;
use std::sync::Mutex;
use std::{env, fs};

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let argumentos: Vec<String> = env::args().skip(1).collect();
    let [carpeta, propia] = &argumentos[..] else {
        return Err("uso: biblioteca CARPETA DIRECCIÓN".into());
    };
    let carpeta = Path::new(carpeta);
    fs::create_dir_all(carpeta)?;
    let almacen = AlmacenDiario::abrir(&carpeta.join("prestamos.jsonl"))?;
    let biblioteca = Mutex::new(Biblioteca::nueva(almacen));
    let avisos = Mutex::new(Avisos::abrir(&carpeta.join("avisos.jsonl"))?);
    let oyente = TcpListener::bind(propia)?;
    println!("biblioteca en {}", oyente.local_addr()?);
    servir(&oyente, |p| {
        let mut avisos = avisos
            .lock()
            .expect("ningún hilo entra en pánico con ellos");
        if p["orden"] == "avisos" {
            return avisos.responder(p);
        }
        let respuesta = responder(&biblioteca, hoy(), &p);
        // Avisar es una llamada, y si falla queda pendiente para la próxima.
        let mut biblioteca = biblioteca
            .lock()
            .expect("ningún hilo entra en pánico con ella");
        if let Err(e) = biblioteca.repartir(&mut *avisos) {
            eprintln!("biblioteca: {e:?}");
        }
        respuesta
    })?;
    Ok(())
}
