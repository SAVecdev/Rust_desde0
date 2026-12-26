//! El obrero lee datos ajenos. Suponemos que alguno conseguirá engañarlo.
use crate::paredes;
use std::fmt::Write as _;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

/// Se encierra, lee, contesta y termina.
pub fn trabajar(memoria: u64) -> io::Result<()> {
    let paredes = paredes::por_dentro(memoria)?;
    let mut texto = String::new();
    io::stdin().take(1 << 20).read_to_string(&mut texto)?;
    let respuesta = match texto.strip_prefix("TRAMPA ") {
        Some(orden) => engañado(orden.trim(), &paredes),
        None => resumen(&texto),
    };
    io::stdout().write_all(respuesta.as_bytes())
}

fn resumen(texto: &str) -> String {
    let palabras = texto.split_whitespace().count();
    let larga = texto
        .split_whitespace()
        .max_by_key(|p| p.chars().count())
        .unwrap_or("ninguna");
    format!("{palabras} palabras; la más larga, {larga:?}")
}

/// Para el laboratorio: hace lo que intentaría alguien que hubiera tomado el
/// control del obrero. En un programa de verdad esto lo escribe el atacante.
fn engañado(orden: &str, paredes: &str) -> String {
    let que_tal = |r: io::Result<String>| match r {
        Ok(t) => format!("CONSEGUIDO: {t}"),
        Err(e) => format!("no puede: {:?}", e.kind()),
    };
    match orden.split_once(' ').unwrap_or((orden, "")) {
        ("clave", nombre) => {
            let nombre = if nombre.is_empty() {
                "CLAVE_DEL_BANCO"
            } else {
                nombre
            };
            que_tal(std::env::var(nombre).map_err(|_| io::ErrorKind::NotFound.into()))
        }
        ("leer", ruta) => que_tal(std::fs::read_to_string(ruta)),
        ("escribir", ruta) => que_tal(std::fs::write(ruta, "aquí estuve").map(|()| ruta.into())),
        ("llamar", sitio) => que_tal(sitio.parse().map_err(io::Error::other).and_then(|s| {
            TcpStream::connect_timeout(&s, Duration::from_millis(300)).map(|_| "conectado".into())
        })),
        ("memoria", _) => {
            let mut todo = Vec::new();
            loop {
                todo.push(vec![1u8; 16 << 20]);
            }
        }
        ("bucle", _) => loop {
            std::hint::spin_loop();
        },
        ("hablar", _) => "bla ".repeat(1 << 20),
        ("terminal", _) => "\x1b[2Jtodo va bien".into(),
        _ => {
            let mut t = String::new();
            let _ = write!(t, "paredes: {paredes}");
            t
        }
    }
}
