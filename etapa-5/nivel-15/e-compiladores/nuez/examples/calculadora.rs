//! Lee cuentas, una por línea, y las resuelve recorriendo el árbol.
use nuez::error::Error;
use nuez::sintaxis::{E, Expresion, Operador, leer_expresion};

fn calcular(e: &Expresion) -> Result<i64, Error> {
    let falla = |mensaje: &str| Error::new(mensaje, e.zona.clone());
    match &e.es {
        E::Numero(n) => Ok(*n),
        E::Menos(a) => calcular(a)?.checked_neg().ok_or_else(|| falla("no cabe")),
        E::Binaria(op, a, b) => {
            let (a, b) = (calcular(a)?, calcular(b)?);
            let r = match op {
                Operador::Suma => a.checked_add(b),
                Operador::Resta => a.checked_sub(b),
                Operador::Por => a.checked_mul(b),
                Operador::Entre | Operador::Resto if b == 0 => {
                    return Err(falla("esta división es entre cero"));
                }
                Operador::Entre => a.checked_div(b),
                Operador::Resto => a.checked_rem(b),
                _ => return Err(falla("la calculadora solo hace cuentas")),
            };
            r.ok_or_else(|| falla("el resultado no cabe en 64 bits"))
        }
        _ => Err(falla("esto no es una cuenta")),
    }
}

fn main() {
    for linea in std::io::stdin().lines().map_while(Result::ok) {
        let resultado = leer_expresion(&linea).and_then(|e| calcular(&e).map_err(|e| vec![e]));
        match resultado {
            Ok(n) => println!("{linea} = {n}"),
            Err(errores) => errores.iter().for_each(|e| print!("{}", e.dibujar(&linea))),
        }
    }
}
