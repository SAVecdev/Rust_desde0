#[path = "../lib.rs"]
pub mod fundamentos;

use fundamentos::{leer, numero};
use std::io;

fn convertir(valor: f64, origen: &str) -> Option<(f64, &'static str)> {
    let (salida, unidad) = match origen {
        "C" => (valor * (9.0 / 5.0) + 32.0, "F"),
        "F" => ((valor - 32.0) * (5.0 / 9.0), "C"),
        _ => return None,
    };
    if salida.is_finite() {
        Some((salida, unidad))
    } else {
        None
    }
}

fn main() -> io::Result<()> {
    let origen = leer("Unidad de origen (C o F):")?.to_ascii_uppercase();
    let valor = numero("Temperatura:")?;
    match convertir(valor, &origen) {
        Some((n, unidad)) => println!("{n:.2} °{unidad}"),
        None => println!("Unidad inválida o resultado fuera de rango"),
    }
    Ok(())
}

#[test]
fn referencias() {
    assert_eq!(convertir(0.0, "C"), Some((32.0, "F")));
    assert_eq!(convertir(32.0, "F"), Some((0.0, "C")));
    assert_eq!(convertir(-40.0, "C"), Some((-40.0, "F")));
    assert_eq!(convertir(1.0, "K"), None);
}

#[test]
fn ida_y_vuelta() {
    let (f, _) = convertir(21.7, "C").unwrap();
    let (c, _) = convertir(f, "F").unwrap();
    assert!((c - 21.7).abs() < 1e-9);
}
