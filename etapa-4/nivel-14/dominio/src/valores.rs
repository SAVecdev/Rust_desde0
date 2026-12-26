use std::fmt;
use std::str::FromStr;

/// El número de un socio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SocioId(pub u32);

impl fmt::Display for SocioId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "socio {}", self.0)
    }
}

/// Un día, contado desde el 1 de enero de 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Dia(pub u32);

impl Dia {
    pub fn mas(self, dias: u32) -> Self {
        Self(self.0.saturating_add(dias))
    }

    /// Cuántos días han pasado desde `otro`. Cero si aún no ha llegado.
    pub fn desde(self, otro: Self) -> u32 {
        self.0.saturating_sub(otro.0)
    }
}

impl fmt::Display for Dia {
    /// Año, mes y día.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Los años se cuentan desde marzo, para que el 29 de febrero quede al
        // final y los meses sigan un ciclo regular.
        let dias = self.0 + 719_468;
        let era = dias / 146_097;
        let del_era = dias % 146_097;
        let anio = (del_era - del_era / 1460 + del_era / 36_524 - del_era / 146_096) / 365;
        let del_anio = del_era - (365 * anio + anio / 4 - anio / 100);
        let mes = (5 * del_anio + 2) / 153;
        let dia = del_anio - (153 * mes + 2) / 5 + 1;
        let (mes, vuelta) = if mes < 10 { (mes + 3, 0) } else { (mes - 9, 1) };
        write!(f, "{:04}-{mes:02}-{dia:02}", era * 400 + anio + vuelta)
    }
}

/// Un ISBN de trece cifras. Si existe, su cifra de control es correcta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Isbn(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IsbnIncorrecto;

impl fmt::Display for IsbnIncorrecto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("no es un ISBN de trece cifras correcto")
    }
}

impl std::error::Error for IsbnIncorrecto {}

impl FromStr for Isbn {
    type Err = IsbnIncorrecto;

    /// Admite guiones, como vienen impresos en los libros.
    fn from_str(texto: &str) -> Result<Self, IsbnIncorrecto> {
        let (mut numero, mut suma, mut cifras) = (0_u64, 0, 0);
        for letra in texto.chars().filter(|c| *c != '-') {
            let cifra = letra.to_digit(10).ok_or(IsbnIncorrecto)?;
            if cifras == 13 {
                return Err(IsbnIncorrecto);
            }
            suma += cifra * if cifras % 2 == 0 { 1 } else { 3 };
            numero = numero * 10 + u64::from(cifra);
            cifras += 1;
        }
        if cifras == 13 && suma % 10 == 0 {
            Ok(Self(numero))
        } else {
            Err(IsbnIncorrecto)
        }
    }
}

impl fmt::Display for Isbn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:013}", self.0)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_dias_se_escriben_como_fechas() {
        for (dia, fecha) in [
            (0, "1970-01-01"),
            (59, "1970-03-01"),
            (11_016, "2000-02-29"),
            (20_813, "2026-12-26"),
            (47_540, "2100-02-28"),
            (47_541, "2100-03-01"),
        ] {
            assert_eq!(Dia(dia).to_string(), fecha);
        }
    }

    #[test]
    fn el_isbn_se_comprueba_al_crearlo() {
        let isbn: Isbn = "978-0-306-40615-7".parse().unwrap();
        assert_eq!(isbn.to_string(), "9780306406157");
        for malo in [
            "",
            "978-0-306-40615-8",
            "97803064061570",
            "978030640615x",
            "7",
        ] {
            assert_eq!(malo.parse::<Isbn>(), Err(IsbnIncorrecto), "{malo}");
        }
    }
}
