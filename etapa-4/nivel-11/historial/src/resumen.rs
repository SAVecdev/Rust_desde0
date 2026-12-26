use crate::Historial;

/// Algo que se puede medir con un número.
#[diagnostic::on_unimplemented(
    message = "`{Self}` no se puede resumir",
    label = "no es una magnitud",
    note = "si el campo no se debe resumir, márcalo con `#[resumir(omitir)]`"
)]
pub trait Magnitud {
    /// El valor como decimal.
    fn en_f64(&self) -> f64;
}

macro_rules! magnitudes {
    ($($tipo:ty),+ $(,)?) => {
        $(impl Magnitud for $tipo {
            fn en_f64(&self) -> f64 {
                f64::from(*self)
            }
        })+
    };
}

magnitudes!(u8, u16, u32, i8, i16, i32, f32, f64);

/// El menor, el mayor y la media de una magnitud.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rango {
    /// El valor más pequeño.
    pub minimo: f64,
    /// El valor más grande.
    pub maximo: f64,
    /// La media aritmética.
    pub media: f64,
}

/// Va calculando un [`Rango`] valor a valor.
#[derive(Debug, Clone, Copy, Default)]
pub struct Acumulador {
    cuantos: u32,
    suma: f64,
    extremos: Option<(f64, f64)>,
}

impl Acumulador {
    /// Un acumulador que no ha visto nada.
    pub const fn nuevo() -> Self {
        Self {
            cuantos: 0,
            suma: 0.0,
            extremos: None,
        }
    }

    /// Tiene en cuenta un valor más.
    pub fn anotar(&mut self, valor: f64) {
        self.cuantos += 1;
        self.suma += valor;
        let (minimo, maximo) = self.extremos.unwrap_or((valor, valor));
        self.extremos = Some((minimo.min(valor), maximo.max(valor)));
    }

    /// El resultado, o `None` si no se ha anotado nada.
    pub fn rango(&self) -> Option<Rango> {
        let (minimo, maximo) = self.extremos?;
        Some(Rango {
            minimo,
            maximo,
            media: self.suma / f64::from(self.cuantos),
        })
    }
}

/// Un tipo cuyas muestras se pueden resumir. Se implementa con `#[derive(Resumir)]`.
pub trait Resumir {
    /// Un struct con un [`Rango`] por cada campo resumido.
    type Resumen;

    /// Resume las muestras, o devuelve `None` si no hay ninguna.
    fn resumir<'a>(muestras: impl Iterator<Item = &'a Self>) -> Option<Self::Resumen>
    where
        Self: 'a;
}

impl<T: Resumir, const N: usize> Historial<T, N> {
    /// Resume todo lo que guarda.
    pub fn resumen(&self) -> Option<T::Resumen> {
        T::resumir(self.iter())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::Resumir; // el trait y la macro, con el mismo nombre

    #[derive(Resumir)]
    struct Punto<T: Magnitud> {
        x: T,
        y: i32,
        #[resumir(omitir)]
        _nota: &'static str,
    }

    #[test]
    fn resume_cada_campo_por_su_cuenta() {
        let puntos: Historial<_, 2> = [(9.0, 9), (1.0, -4), (2.0, 6)]
            .map(|(x, y)| Punto { x, y, _nota: "" })
            .into_iter()
            .collect();
        let r = puntos.resumen().unwrap();
        assert_eq!((r.x.minimo, r.x.maximo, r.x.media), (1.0, 2.0, 1.5));
        assert_eq!((r.y.minimo, r.y.maximo, r.y.media), (-4.0, 6.0, 1.0));
    }

    #[test]
    fn sin_muestras_no_hay_resumen() {
        assert_eq!(Historial::<Punto<f32>, 1>::nuevo().resumen(), None);
    }
}
