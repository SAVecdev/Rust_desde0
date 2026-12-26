//! Envía una petición y enseña la respuesta.
//!
//! `pedir DIRECCIÓN ORDEN SOCIO [ISBN]`

use serde_json::json;
use std::env;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let argumentos: Vec<String> = env::args().skip(1).collect();
    let (direccion, orden, socio, isbn) = match &argumentos[..] {
        [d, o, s] => (d, o, s, None),
        [d, o, s, i] => (d, o, s, Some(i)),
        _ => return Err("uso: pedir DIRECCIÓN ORDEN SOCIO [ISBN]".into()),
    };
    let socio: u32 = socio.parse()?;
    let mut peticion = json!({ "orden": orden, "socio": socio });
    if let Some(isbn) = isbn {
        peticion["isbn"] = json!(isbn);
    }
    println!("{}", adaptadores::pedir(direccion.parse()?, &peticion)?);
    Ok(())
}
