#[path = "../lib.rs"]
pub mod fundamentos;

use fundamentos::{leer, numero};
use std::io;

fn calcular(a: f64, op: &str, b: f64) -> Result<f64, &'static str> {
    let valor = match op {
        "+" => a + b,
        "-" => a - b,
        "*" => a * b,
        "/" if b == 0.0 => return Err("División entre cero"),
        "/" => a / b,
        _ => return Err("Operación desconocida"),
    };
    if valor.is_finite() {
        Ok(valor)
    } else {
        Err("Resultado fuera de rango")
    }
}

fn main() -> io::Result<()> {
    let a = numero("Primer número:")?;
    let op = leer("Operación (+ - * /):")?;
    let b = numero("Segundo número:")?;
    match calcular(a, &op, b) {
        Ok(valor) => println!("Resultado: {valor}"),
        Err(motivo) => println!("{motivo}"),
    }
    Ok(())
}

#[test]
fn operaciones() {
    assert_eq!(calcular(2.0, "+", 3.0), Ok(5.0));
    assert_eq!(calcular(3.0, "-", 3.0), Ok(0.0));
    assert_eq!(calcular(2.0, "*", -3.0), Ok(-6.0));
    assert_eq!(calcular(7.0, "/", 2.0), Ok(3.5));
}

#[test]
fn errores() {
    assert!(calcular(1.0, "/", -0.0).is_err());
    assert!(calcular(1.0, "?", 2.0).is_err());
    assert!(calcular(f64::MAX, "*", 2.0).is_err());
}
