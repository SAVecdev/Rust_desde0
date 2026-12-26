use serde::{Deserialize, Serialize};
use std::fmt;
use std::iter::Sum;
use std::str::FromStr;
use thiserror::Error;

/// Un importe en céntimos enteros.
///
/// ```
/// use gastos::Dinero;
///
/// let precio: Dinero = "3,05".parse().unwrap();
/// assert_eq!(precio, Dinero::centimos(305));
/// assert!("3,5".parse::<Dinero>().is_err());
/// ```
#[derive(
    Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Dinero(u64);

/// El texto no es un importe.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("«{0}» no es un importe. Escribe algo como 12 o 12,50")]
pub struct ErrorDinero(String);

impl Dinero {
    /// Crea un importe a partir de sus céntimos.
    pub fn centimos(n: u64) -> Self {
        Self(n)
    }

    /// Indica si el importe es cero.
    pub fn es_cero(self) -> bool {
        self.0 == 0
    }
}

impl FromStr for Dinero {
    type Err = ErrorDinero;

    fn from_str(texto: &str) -> Result<Self, ErrorDinero> {
        let leer = || {
            let (euros, resto) = texto.split_once(',').unwrap_or((texto, "00"));
            let cifras = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
            if !cifras(euros) || !cifras(resto) || resto.len() != 2 {
                return None;
            }
            let euros: u64 = euros.parse().ok()?;
            let resto: u64 = resto.parse().ok()?;
            euros.checked_mul(100)?.checked_add(resto)
        };
        leer()
            .map(Self)
            .ok_or_else(|| ErrorDinero(texto.to_string()))
    }
}

impl fmt::Display for Dinero {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.pad(&format!("{},{:02} €", self.0 / 100, self.0 % 100))
    }
}

impl Sum for Dinero {
    fn sum<I: Iterator<Item = Self>>(importes: I) -> Self {
        Self(importes.fold(0, |total, d| total.saturating_add(d.0)))
    }
}
