//! Las decisiones de la estación. No sabe nada de placas, relojes ni cables.

use crate::Temperatura;

/// Las últimas `N` medidas. Al llenarse, olvida la más vieja.
#[derive(Debug, Clone)]
pub struct Historial<const N: usize> {
    medidas: [i32; N],
    total: usize,
}

impl<const N: usize> Default for Historial<N> {
    fn default() -> Self {
        Self::nuevo()
    }
}

impl<const N: usize> Historial<N> {
    pub const fn nuevo() -> Self {
        const { assert!(N > 0, "un historial de cero medidas no sirve de nada") };
        Self {
            medidas: [0; N],
            total: 0,
        }
    }

    pub fn anotar(&mut self, t: Temperatura) {
        self.medidas[self.total % N] = t.0;
        self.total += 1;
    }

    fn guardadas(&self) -> &[i32] {
        &self.medidas[..self.total.min(N)]
    }

    pub fn media(&self) -> Option<Temperatura> {
        let v = self.guardadas();
        let suma: i64 = v.iter().map(|&t| i64::from(t)).sum();
        (!v.is_empty()).then(|| Temperatura((suma / v.len() as i64) as i32))
    }

    pub fn extremos(&self) -> Option<(Temperatura, Temperatura)> {
        let v = self.guardadas();
        Some((Temperatura(*v.iter().min()?), Temperatura(*v.iter().max()?)))
    }
}

/// Alarma con margen: salta al pasar el límite y no calla hasta bajar bastante.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alarma {
    pub limite: Temperatura,
    pub margen: i32,
    pub activa: bool,
}

/// Lo que ha cambiado con la última medida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cambio {
    Ninguno,
    Salta,
    Calla,
}

impl Alarma {
    pub const fn nueva(limite: Temperatura, margen: i32) -> Self {
        Self {
            limite,
            margen,
            activa: false,
        }
    }

    pub fn revisar(&mut self, t: Temperatura) -> Cambio {
        if !self.activa && t > self.limite {
            self.activa = true;
            Cambio::Salta
        } else if self.activa && t.0 < self.limite.0 - self.margen {
            self.activa = false;
            Cambio::Calla
        } else {
            Cambio::Ninguno
        }
    }
}

/// Lo que se puede pedir a la estación por el puerto serie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orden {
    Ver,
    Limite(Temperatura),
    Cada { segundos: u32 },
    Apagar,
}

/// Entiende una línea. Los límites se comprueban aquí y en ningún otro sitio.
pub fn entender(linea: &[u8]) -> Option<Orden> {
    let mut palabras = core::str::from_utf8(linea).ok()?.split_whitespace();
    let orden = match (palabras.next()?, palabras.next()) {
        ("ver", None) => Orden::Ver,
        ("apagar", None) => Orden::Apagar,
        ("limite", Some(n)) => {
            let grados: i32 = n.parse().ok()?;
            (-40..=125)
                .contains(&grados)
                .then_some(Orden::Limite(Temperatura(grados * 1000)))?
        }
        ("cada", Some(n)) => {
            let segundos: u32 = n.parse().ok()?;
            (1..=3600)
                .contains(&segundos)
                .then_some(Orden::Cada { segundos })?
        }
        _ => return None,
    };
    palabras.next().is_none().then_some(orden)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_historial_olvida_lo_viejo() {
        let mut h = Historial::<3>::nuevo();
        assert_eq!(h.media(), None);
        for t in [100_000, 10, 20, 30] {
            h.anotar(Temperatura(t));
        }
        assert_eq!(h.media(), Some(Temperatura(20)));
        assert_eq!(h.extremos(), Some((Temperatura(10), Temperatura(30))));
    }

    #[test]
    fn la_alarma_no_tiembla() {
        let mut a = Alarma::nueva(Temperatura(30_000), 1_000);
        let cambios = [29_900, 30_100, 29_900, 30_100, 29_100, 28_900, 29_900]
            .map(|t| a.revisar(Temperatura(t)));
        use Cambio::*;
        assert_eq!(
            cambios,
            [Ninguno, Salta, Ninguno, Ninguno, Ninguno, Calla, Ninguno]
        );
    }

    #[test]
    fn entiende_ordenes_y_rechaza_disparates() {
        assert_eq!(entender(b"  ver "), Some(Orden::Ver));
        assert_eq!(
            entender(b"limite -5"),
            Some(Orden::Limite(Temperatura(-5_000)))
        );
        assert_eq!(entender(b"cada 60"), Some(Orden::Cada { segundos: 60 }));
        for mala in [
            &b""[..],
            b"cada 0",
            b"cada -1",
            b"limite 900",
            b"limite",
            b"ver todo",
            b"limite 3 4",
            b"\xFF",
        ] {
            assert_eq!(entender(mala), None, "{mala:?}");
        }
    }
}
