use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use thiserror::Error;

/// Un día del calendario, siempre existente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Fecha {
    mes: Mes,
    dia: u8,
}

/// Un mes de un año.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Mes {
    ano: u16,
    mes: u8,
}

/// Por qué un texto no es una fecha o un mes.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErrorFecha {
    /// No tiene la forma esperada.
    #[error("«{0}» no tiene la forma {1}")]
    Formato(String, &'static str),
    /// Tiene la forma, pero ese día no está en el calendario.
    #[error("«{0}» no existe en el calendario")]
    NoExiste(String),
}

impl Fecha {
    /// El mes al que pertenece.
    pub fn mes(self) -> Mes {
        self.mes
    }
}

impl Mes {
    fn dias(self) -> u8 {
        let bisiesto = self.ano.is_multiple_of(4) && !self.ano.is_multiple_of(100)
            || self.ano.is_multiple_of(400);
        match self.mes {
            2 if bisiesto => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }
}

/// Lee exactamente `n` cifras.
fn cifras(texto: &str, n: usize) -> Option<u16> {
    let valido = texto.len() == n && texto.bytes().all(|b| b.is_ascii_digit());
    valido.then(|| texto.parse().ok()).flatten()
}

impl FromStr for Mes {
    type Err = ErrorFecha;

    fn from_str(texto: &str) -> Result<Self, ErrorFecha> {
        let leer = || {
            let (ano, mes) = texto.split_once('-')?;
            Some((cifras(ano, 4)?, u8::try_from(cifras(mes, 2)?).ok()?))
        };
        let (ano, mes) = leer().ok_or_else(|| ErrorFecha::Formato(texto.to_string(), "AAAA-MM"))?;
        if !(1..=12).contains(&mes) {
            return Err(ErrorFecha::NoExiste(texto.to_string()));
        }
        Ok(Self { ano, mes })
    }
}

impl FromStr for Fecha {
    type Err = ErrorFecha;

    fn from_str(texto: &str) -> Result<Self, ErrorFecha> {
        let formato = || ErrorFecha::Formato(texto.to_string(), "AAAA-MM-DD");
        let no_existe = || ErrorFecha::NoExiste(texto.to_string());
        let (mes, dia) = texto.rsplit_once('-').ok_or_else(formato)?;
        let mes: Mes = mes.parse().map_err(|e| match e {
            ErrorFecha::Formato(..) => formato(),
            ErrorFecha::NoExiste(_) => no_existe(),
        })?;
        let dia = cifras(dia, 2).ok_or_else(formato)?;
        let dia = u8::try_from(dia).map_err(|_| no_existe())?;
        if !(1..=mes.dias()).contains(&dia) {
            return Err(no_existe());
        }
        Ok(Self { mes, dia })
    }
}

impl fmt::Display for Mes {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.ano, self.mes)
    }
}

impl fmt::Display for Fecha {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}-{:02}", self.mes, self.dia)
    }
}

impl TryFrom<String> for Fecha {
    type Error = ErrorFecha;

    fn try_from(texto: String) -> Result<Self, ErrorFecha> {
        texto.parse()
    }
}

impl From<Fecha> for String {
    fn from(fecha: Fecha) -> Self {
        fecha.to_string()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn conoce_los_bisiestos() {
        for (texto, existe) in [
            ("2024-02-29", true),
            ("2026-02-29", false),
            ("2000-02-29", true),
            ("1900-02-29", false),
            ("2026-04-31", false),
            ("2026-12-31", true),
            ("2026-00-10", false),
        ] {
            assert_eq!(texto.parse::<Fecha>().is_ok(), existe, "{texto}");
        }
    }

    #[test]
    fn el_orden_es_el_del_calendario() {
        let f = |t: &str| t.parse::<Fecha>().unwrap();
        assert!(f("2025-12-31") < f("2026-01-01"));
        assert!(f("2026-01-09") < f("2026-01-10"));
    }
}
