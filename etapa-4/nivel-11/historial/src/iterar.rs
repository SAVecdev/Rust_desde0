use crate::Historial;
use std::iter::FusedIterator;
use std::slice;

/// Recorre un historial prestado, de lo más antiguo a lo más reciente.
#[derive(Debug)]
pub struct Iter<'a, T> {
    primera: slice::Iter<'a, T>,
    segunda: slice::Iter<'a, T>,
}

impl<T> Clone for Iter<'_, T> {
    fn clone(&self) -> Self {
        Self {
            primera: self.primera.clone(),
            segunda: self.segunda.clone(),
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.primera.next().or_else(|| self.segunda.next())
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let quedan = self.primera.len() + self.segunda.len();
        (quedan, Some(quedan))
    }
}

impl<T> DoubleEndedIterator for Iter<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.segunda
            .next_back()
            .or_else(|| self.primera.next_back())
    }
}

impl<T> ExactSizeIterator for Iter<'_, T> {}
impl<T> FusedIterator for Iter<'_, T> {}

/// Recorre un historial quedándose con su contenido.
#[derive(Debug)]
pub struct IntoIter<T, const N: usize>(Historial<T, N>);

impl<T, const N: usize> Iterator for IntoIter<T, N> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        self.0.sacar()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.0.largo(), Some(self.0.largo()))
    }
}

impl<T, const N: usize> ExactSizeIterator for IntoIter<T, N> {}
impl<T, const N: usize> FusedIterator for IntoIter<T, N> {}

impl<T, const N: usize> Historial<T, N> {
    /// Recorre el contenido, de lo más antiguo a lo más reciente.
    pub fn iter(&self) -> Iter<'_, T> {
        let (primera, segunda) = self.partes();
        Iter {
            primera: primera.iter(),
            segunda: segunda.iter(),
        }
    }
}

impl<'a, T, const N: usize> IntoIterator for &'a Historial<T, N> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Iter<'a, T> {
        self.iter()
    }
}

impl<T, const N: usize> IntoIterator for Historial<T, N> {
    type Item = T;
    type IntoIter = IntoIter<T, N>;

    fn into_iter(self) -> IntoIter<T, N> {
        IntoIter(self)
    }
}

impl<T, const N: usize> Extend<T> for Historial<T, N> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, valores: I) {
        for valor in valores {
            self.apuntar(valor);
        }
    }
}

impl<T, const N: usize> FromIterator<T> for Historial<T, N> {
    fn from_iter<I: IntoIterator<Item = T>>(valores: I) -> Self {
        let mut nuevo = Self::nuevo();
        nuevo.extend(valores);
        nuevo
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn se_recorre_en_los_dos_sentidos() {
        let h: Historial<_, 4> = (1..=6).collect();
        assert_eq!(h.iter().collect::<Vec<_>>(), [&3, &4, &5, &6]);
        assert_eq!(h.iter().rev().collect::<Vec<_>>(), [&6, &5, &4, &3]);
        let mut i = h.iter();
        assert_eq!((i.next(), i.next_back(), i.len()), (Some(&3), Some(&6), 2));
    }

    #[test]
    fn dejarlo_a_medias_suelta_el_resto() {
        let h: Historial<String, 3> = ["a", "b", "c"].map(String::from).into_iter().collect();
        let mut i = h.into_iter();
        assert_eq!(i.next().as_deref(), Some("a"));
        assert_eq!(i.len(), 2);
    }
}
