use crate::Red;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fmt;

/// Qué significa «mejor».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Criterio {
    /// Llegar cuanto antes.
    Minutos,
    /// Pasar por menos estaciones y, a igualdad, llegar antes.
    Paradas,
}

/// Un camino de principio a fin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ruta<'r> {
    /// Estaciones por orden, con el origen y el destino.
    pub paradas: Vec<&'r str>,
    /// Duración total.
    pub minutos: u64,
}

/// La estación no está en la red.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desconocida(pub String);

impl fmt::Display for Desconocida {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "no hay ninguna estación llamada «{}»", self.0)
    }
}

impl std::error::Error for Desconocida {}

/// Lo que cuesta llegar. El orden de los campos decide qué importa primero.
type Coste = (u64, u64);

impl Criterio {
    fn sumar(self, (a, b): Coste, minutos: u32) -> Coste {
        let minutos = u64::from(minutos);
        match self {
            Self::Minutos => (a + minutos, b + 1),
            Self::Paradas => (a + 1, b + minutos),
        }
    }

    fn minutos(self, (a, b): Coste) -> u64 {
        match self {
            Self::Minutos => a,
            Self::Paradas => b,
        }
    }
}

impl Red {
    /// El mejor camino entre dos estaciones, o `None` si no están conectadas.
    ///
    /// # Errors
    ///
    /// Falla si alguna de las dos no existe.
    pub fn ruta(
        &self,
        origen: &str,
        destino: &str,
        criterio: Criterio,
    ) -> Result<Option<Ruta<'_>>, Desconocida> {
        let indice = |nombre: &str| {
            self.indice(nombre)
                .ok_or_else(|| Desconocida(nombre.to_string()))
        };
        let (origen, destino) = (indice(origen)?, indice(destino)?);

        let total = self.estaciones().len();
        let mut mejor: Vec<Option<Coste>> = vec![None; total];
        let mut anterior: Vec<Option<usize>> = vec![None; total];
        let mut pendientes = BinaryHeap::from([Reverse(((0, 0), origen))]);
        mejor[origen] = Some((0, 0));

        while let Some(Reverse((coste, aqui))) = pendientes.pop() {
            if aqui == destino {
                return Ok(Some(Ruta {
                    paradas: self.reconstruir(&anterior, destino),
                    minutos: criterio.minutos(coste),
                }));
            }
            if mejor[aqui].is_some_and(|m| coste > m) {
                continue; // apunte viejo: ya llegamos aquí por menos
            }
            for tramo in self.tramos(aqui) {
                let nuevo = criterio.sumar(coste, tramo.minutos);
                if mejor[tramo.destino].is_none_or(|m| nuevo < m) {
                    mejor[tramo.destino] = Some(nuevo);
                    anterior[tramo.destino] = Some(aqui);
                    pendientes.push(Reverse((nuevo, tramo.destino)));
                }
            }
        }
        Ok(None)
    }

    fn reconstruir(&self, anterior: &[Option<usize>], destino: usize) -> Vec<&str> {
        let mut paradas: Vec<&str> = std::iter::successors(Some(destino), |&i| anterior[i])
            .map(|i| self.nombre(i))
            .collect();
        paradas.reverse();
        paradas
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn red() -> Red {
        "a ; b ; 1\nb ; c ; 1\na ; c ; 5\nx ; y ; 1"
            .parse()
            .unwrap()
    }

    #[test]
    fn el_criterio_cambia_el_camino() {
        let red = red();
        let rapida = red.ruta("a", "c", Criterio::Minutos).unwrap().unwrap();
        assert_eq!((rapida.paradas, rapida.minutos), (vec!["a", "b", "c"], 2));
        let directa = red.ruta("a", "c", Criterio::Paradas).unwrap().unwrap();
        assert_eq!((directa.paradas, directa.minutos), (vec!["a", "c"], 5));
    }

    #[test]
    fn casos_extremos() {
        let red = red();
        let quieto = red.ruta("a", "a", Criterio::Minutos).unwrap().unwrap();
        assert_eq!((quieto.paradas, quieto.minutos), (vec!["a"], 0));
        assert_eq!(red.ruta("a", "x", Criterio::Minutos), Ok(None));
        assert_eq!(
            red.ruta("a", "z", Criterio::Minutos),
            Err(Desconocida(String::from("z")))
        );
    }
}
