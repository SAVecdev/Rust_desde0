#[path = "../lib.rs"]
pub mod fundamentos;

use fundamentos::leer;
use std::io;

fn cambiar(saldo: u64, orden: &str, importe: u64) -> Result<u64, &'static str> {
    if importe == 0 {
        return Err("Importe inválido");
    }
    match orden {
        "I" => saldo.checked_add(importe).ok_or("Saldo fuera de rango"),
        "R" => saldo.checked_sub(importe).ok_or("Saldo insuficiente"),
        _ => Err("Orden desconocida"),
    }
}

fn main() -> io::Result<()> {
    let mut saldo = 1000_u64;
    loop {
        println!("Saldo {}.{:02}", saldo / 100, saldo % 100);
        let orden = leer("I ingreso, R retiro, C consulta, S salir")?.to_ascii_uppercase();
        match orden.as_str() {
            "S" => break,
            "C" => continue,
            "I" | "R" => {}
            _ => {
                println!("Orden desconocida");
                continue;
            }
        }
        let texto = leer("Importe en céntimos enteros:")?;
        let importe = match texto.parse::<u64>() {
            Ok(n) => n,
            Err(_) => {
                println!("Importe inválido");
                continue;
            }
        };
        match cambiar(saldo, &orden, importe) {
            Ok(nuevo) => saldo = nuevo,
            Err(motivo) => println!("{motivo}"),
        }
    }
    Ok(())
}

#[test]
fn acepta_el_limite() {
    assert_eq!(cambiar(1000, "R", 1000), Ok(0));
    assert_eq!(cambiar(0, "I", 5), Ok(5));
}

#[test]
fn rechazos() {
    assert_eq!(cambiar(1000, "R", 1001), Err("Saldo insuficiente"));
    assert!(cambiar(1000, "I", 0).is_err());
    assert!(cambiar(u64::MAX, "I", 1).is_err());
    assert!(cambiar(1000, "X", 1).is_err());
}
