use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]
enum ErrorHora {
    #[error("«{0}» no tiene la forma HH:MM")]
    Forma(String),
    #[error("«{texto}» no es un número")]
    Numero {
        texto: String,
        source: ParseIntError,
    },
    #[error("las {0} no existen")]
    Imposible(u8),
}

fn hora(texto: &str) -> Result<(u8, u8), ErrorHora> {
    let (h, m) = texto
        .split_once(':')
        .ok_or_else(|| ErrorHora::Forma(texto.to_string()))?;
    let leer = |t: &str| {
        t.parse::<u8>().map_err(|source| ErrorHora::Numero {
            texto: t.to_string(),
            source,
        })
    };
    let (h, m) = (leer(h)?, leer(m)?);
    if h > 23 || m > 59 {
        return Err(ErrorHora::Imposible(h));
    }
    Ok((h, m))
}

fn main() {
    use std::error::Error;
    for t in ["12:30", "1230", "12:x", "25:00"] {
        match hora(t) {
            Ok(h) => println!("{h:?}"),
            Err(e) => println!("{e} | causa: {:?}", e.source().map(|c| c.to_string())),
        }
    }
}
