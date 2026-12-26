#[path = "../lib.rs"]
pub mod fundamentos;

use fundamentos::leer;
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

fn intento(texto: &str) -> Option<u32> {
    match texto.parse::<u32>() {
        Ok(n) if (1..=100).contains(&n) => Some(n),
        _ => None,
    }
}

fn main() -> io::Result<()> {
    let secreto = match std::env::args().nth(1) {
        Some(arg) => match intento(&arg) {
            Some(n) => n,
            None => {
                println!("El secreto debe estar entre 1 y 100");
                return Ok(());
            }
        },
        None => {
            let tiempo = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default();
            tiempo.subsec_nanos() % 100_000 / 1000 + 1
        }
    };
    let mut usados = 0;
    while usados < 7 {
        let texto = leer("Adivina del 1 al 100:")?;
        let n = match intento(&texto) {
            Some(n) => n,
            None => {
                println!("Entrada inválida, sigues con los mismos intentos");
                continue;
            }
        };
        usados += 1;
        if n == secreto {
            println!("Acertaste en {usados}");
            return Ok(());
        }
        if n < secreto {
            println!("Más alto");
        } else {
            println!("Más bajo");
        }
    }
    println!("Fin de la partida. Era {secreto}");
    Ok(())
}

#[test]
fn fronteras() {
    assert_eq!(intento("0"), None);
    assert_eq!(intento("1"), Some(1));
    assert_eq!(intento("100"), Some(100));
    assert_eq!(intento("101"), None);
    assert_eq!(intento("abc"), None);
}
