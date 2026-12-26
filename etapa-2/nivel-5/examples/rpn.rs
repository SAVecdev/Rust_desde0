use std::error::Error;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
enum ErrorRpn {
    Desconocida(String),
    FaltanNumeros,
    SobranNumeros(usize),
    DivisionEntreCero,
    Desbordamiento,
}

impl fmt::Display for ErrorRpn {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Desconocida(t) => write!(f, "no entiendo «{t}»"),
            Self::FaltanNumeros => write!(f, "faltan números"),
            Self::SobranNumeros(n) => write!(f, "quedan {n} números sin operar"),
            Self::DivisionEntreCero => write!(f, "división entre cero"),
            Self::Desbordamiento => write!(f, "el resultado no cabe"),
        }
    }
}

impl Error for ErrorRpn {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ficha {
    Numero(i64),
    Suma,
    Resta,
    Producto,
    Division,
}

impl FromStr for Ficha {
    type Err = ErrorRpn;

    fn from_str(texto: &str) -> Result<Self, ErrorRpn> {
        Ok(match texto {
            "+" => Self::Suma,
            "-" => Self::Resta,
            "*" => Self::Producto,
            "/" => Self::Division,
            _ => Self::Numero(
                texto
                    .parse()
                    .map_err(|_| ErrorRpn::Desconocida(texto.to_string()))?,
            ),
        })
    }
}

fn evaluar(texto: &str) -> Result<i64, ErrorRpn> {
    let mut pila: Vec<i64> = Vec::new();
    for parte in texto.split_whitespace() {
        let ficha: Ficha = parte.parse()?;
        if let Ficha::Numero(n) = ficha {
            pila.push(n);
            continue;
        }
        let b = pila.pop().ok_or(ErrorRpn::FaltanNumeros)?;
        let a = pila.pop().ok_or(ErrorRpn::FaltanNumeros)?;
        let resultado = match ficha {
            Ficha::Numero(n) => Some(n),
            Ficha::Suma => a.checked_add(b),
            Ficha::Resta => a.checked_sub(b),
            Ficha::Producto => a.checked_mul(b),
            Ficha::Division if b == 0 => return Err(ErrorRpn::DivisionEntreCero),
            Ficha::Division => a.checked_div(b),
        };
        pila.push(resultado.ok_or(ErrorRpn::Desbordamiento)?);
    }
    match pila.as_slice() {
        [] => Err(ErrorRpn::FaltanNumeros),
        [unico] => Ok(*unico),
        varios => Err(ErrorRpn::SobranNumeros(varios.len())),
    }
}

fn main() {
    for texto in ["3 4 + 2 *", "5 3 -", "1 +", "1 2", "4 0 /", "2 x *"] {
        match evaluar(texto) {
            Ok(n) => println!("{texto} = {n}"),
            Err(e) => println!("{texto}: {e}"),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn opera_en_orden() {
        assert_eq!(evaluar("3 4 + 2 *"), Ok(14));
        assert_eq!(evaluar("5 3 -"), Ok(2));
        assert_eq!(evaluar("20 2 /"), Ok(10));
    }

    #[test]
    fn un_numero_solo() {
        assert_eq!(evaluar("-7"), Ok(-7));
    }

    #[test]
    fn faltan_o_sobran() {
        assert_eq!(evaluar(""), Err(ErrorRpn::FaltanNumeros));
        assert_eq!(evaluar("1 +"), Err(ErrorRpn::FaltanNumeros));
        assert_eq!(evaluar("1 2 3"), Err(ErrorRpn::SobranNumeros(3)));
    }

    #[test]
    fn cuentas_imposibles() {
        assert_eq!(evaluar("1 0 /"), Err(ErrorRpn::DivisionEntreCero));
        let enorme = format!("{} 1 +", i64::MAX);
        assert_eq!(evaluar(&enorme), Err(ErrorRpn::Desbordamiento));
    }

    #[test]
    fn ficha_desconocida() {
        assert_eq!(
            evaluar("2 x *"),
            Err(ErrorRpn::Desconocida(String::from("x")))
        );
    }
}
