use crate::{Dia, Isbn, SocioId};
use std::fmt;

/// Un libro que alguien se ha llevado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prestamo {
    pub isbn: Isbn,
    pub vence: Dia,
    pub renovado: bool,
}

/// Un socio con sus préstamos. Todas las reglas pasan por aquí.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Socio {
    id: SocioId,
    prestamos: Vec<Prestamo>,
}

/// Algo que ya ha ocurrido y que a otros puede interesarles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suceso {
    Prestado {
        socio: SocioId,
        isbn: Isbn,
        vence: Dia,
    },
    Renovado {
        socio: SocioId,
        isbn: Isbn,
        vence: Dia,
    },
    Devuelto {
        socio: SocioId,
        isbn: Isbn,
        dias_tarde: u32,
    },
}

/// Por qué la biblioteca dice que no.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Negativa {
    DemasiadosPrestamos,
    TieneVencidos,
    YaLoTiene,
    NoLoTiene,
    YaRenovado,
}

impl fmt::Display for Negativa {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::DemasiadosPrestamos => "ya tiene el máximo de libros",
            Self::TieneVencidos => "tiene libros sin devolver a tiempo",
            Self::YaLoTiene => "ya tiene ese libro",
            Self::NoLoTiene => "no tiene ese libro",
            Self::YaRenovado => "ese préstamo ya se renovó una vez",
        })
    }
}

impl std::error::Error for Negativa {}

impl Socio {
    pub const MAXIMO: usize = 3;
    pub const PLAZO: u32 = 21;

    pub fn nuevo(id: SocioId) -> Self {
        Self {
            id,
            prestamos: Vec::new(),
        }
    }

    /// Reconstruye un socio guardado. No aplica las reglas: ya se aplicaron,
    /// y pudieron ser otras.
    pub fn recuperar(id: SocioId, prestamos: Vec<Prestamo>) -> Self {
        Self { id, prestamos }
    }

    pub fn id(&self) -> SocioId {
        self.id
    }

    pub fn prestamos(&self) -> &[Prestamo] {
        &self.prestamos
    }

    pub fn prestar(&mut self, isbn: Isbn, hoy: Dia) -> Result<Suceso, Negativa> {
        if self.prestamos.iter().any(|p| p.isbn == isbn) {
            return Err(Negativa::YaLoTiene);
        }
        if self.tiene_vencidos(hoy) {
            return Err(Negativa::TieneVencidos);
        }
        if self.prestamos.len() >= Self::MAXIMO {
            return Err(Negativa::DemasiadosPrestamos);
        }
        let vence = hoy.mas(Self::PLAZO);
        self.prestamos.push(Prestamo {
            isbn,
            vence,
            renovado: false,
        });
        Ok(Suceso::Prestado {
            socio: self.id,
            isbn,
            vence,
        })
    }

    pub fn renovar(&mut self, isbn: Isbn, hoy: Dia) -> Result<Suceso, Negativa> {
        if self.tiene_vencidos(hoy) {
            return Err(Negativa::TieneVencidos);
        }
        let prestamo = self
            .prestamos
            .iter_mut()
            .find(|p| p.isbn == isbn)
            .ok_or(Negativa::NoLoTiene)?;
        if prestamo.renovado {
            return Err(Negativa::YaRenovado);
        }
        prestamo.renovado = true;
        prestamo.vence = hoy.mas(Self::PLAZO);
        Ok(Suceso::Renovado {
            socio: self.id,
            isbn,
            vence: prestamo.vence,
        })
    }

    pub fn devolver(&mut self, isbn: Isbn, hoy: Dia) -> Result<Suceso, Negativa> {
        let i = self
            .prestamos
            .iter()
            .position(|p| p.isbn == isbn)
            .ok_or(Negativa::NoLoTiene)?;
        let prestamo = self.prestamos.remove(i);
        Ok(Suceso::Devuelto {
            socio: self.id,
            isbn,
            dias_tarde: hoy.desde(prestamo.vence),
        })
    }

    fn tiene_vencidos(&self, hoy: Dia) -> bool {
        self.prestamos.iter().any(|p| p.vence < hoy)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use proptest::prelude::*;

    const LIBROS: [&str; 5] = [
        "9780306406157",
        "9788437604947",
        "9780131103627",
        "9781718503106",
        "9781492052593",
    ];

    fn isbn(i: usize) -> Isbn {
        LIBROS[i].parse().unwrap()
    }

    #[test]
    fn como_mucho_tres() {
        let mut s = Socio::nuevo(SocioId(1));
        for i in 0..3 {
            s.prestar(isbn(i), Dia(0)).unwrap();
        }
        assert_eq!(
            s.prestar(isbn(3), Dia(0)),
            Err(Negativa::DemasiadosPrestamos)
        );
        s.devolver(isbn(0), Dia(5)).unwrap();
        assert!(s.prestar(isbn(3), Dia(5)).is_ok());
    }

    #[test]
    fn el_ultimo_dia_cuenta_como_a_tiempo() {
        let mut s = Socio::nuevo(SocioId(1));
        s.prestar(isbn(0), Dia(100)).unwrap();
        assert!(s.prestar(isbn(1), Dia(121)).is_ok());
        assert_eq!(s.prestar(isbn(2), Dia(122)), Err(Negativa::TieneVencidos));
        let suceso = s.devolver(isbn(0), Dia(124)).unwrap();
        assert!(matches!(suceso, Suceso::Devuelto { dias_tarde: 3, .. }));
    }

    #[test]
    fn se_renueva_una_vez() {
        let mut s = Socio::nuevo(SocioId(1));
        s.prestar(isbn(0), Dia(0)).unwrap();
        let suceso = s.renovar(isbn(0), Dia(10)).unwrap();
        assert!(matches!(suceso, Suceso::Renovado { vence: Dia(31), .. }));
        assert_eq!(s.renovar(isbn(0), Dia(11)), Err(Negativa::YaRenovado));
        assert_eq!(s.renovar(isbn(1), Dia(11)), Err(Negativa::NoLoTiene));
    }

    proptest! {
        /// Pase lo que pase, las reglas se cumplen y un «no» no cambia nada.
        #[test]
        fn nunca_se_rompen_las_reglas(
            pasos in prop::collection::vec((0..3_u8, 0..5_usize, 0..15_u32), 0..60),
        ) {
            let mut s = Socio::nuevo(SocioId(1));
            let mut hoy = Dia(0);
            for (que, libro, espera) in pasos {
                hoy = hoy.mas(espera);
                let antes = s.clone();
                let resultado = match que {
                    0 => s.prestar(isbn(libro), hoy),
                    1 => s.renovar(isbn(libro), hoy),
                    _ => s.devolver(isbn(libro), hoy),
                };
                if resultado.is_err() {
                    prop_assert_eq!(&s, &antes);
                }
                prop_assert!(s.prestamos().len() <= Socio::MAXIMO);
                for (i, p) in s.prestamos().iter().enumerate() {
                    prop_assert!(s.prestamos()[..i].iter().all(|q| q.isbn != p.isbn));
                    prop_assert!(p.vence <= hoy.mas(Socio::PLAZO));
                }
            }
        }
    }
}
