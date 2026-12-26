//! Compara la búsqueda con otra tan sencilla que cuesta equivocarse.

use proptest::prelude::*;
use rutas::{Criterio, Red};

type Tramos = Vec<(usize, usize, u32)>;

const ESTACIONES: usize = 8;

fn unos_tramos() -> impl Strategy<Value = Tramos> {
    let tramo = (0..ESTACIONES, 0..ESTACIONES, 0_u32..20);
    prop::collection::vec(tramo, 1..20)
        .prop_map(|t| t.into_iter().filter(|(a, b, _)| a != b).collect())
}

fn construir(tramos: &Tramos) -> Red {
    let mut red = Red::nueva();
    for (a, b, minutos) in tramos {
        red.unir(&a.to_string(), &b.to_string(), *minutos);
    }
    red
}

/// Mejora todas las distancias hasta que ninguna cambia.
fn a_lo_bruto(tramos: &Tramos, origen: usize, peso: impl Fn(u32) -> u64) -> Vec<Option<u64>> {
    let mut mejor = vec![None; ESTACIONES];
    mejor[origen] = Some(0);
    for _ in 0..ESTACIONES {
        for &(a, b, minutos) in tramos {
            for (desde, hasta) in [(a, b), (b, a)] {
                if let Some(d) = mejor[desde] {
                    let nuevo = d + peso(minutos);
                    if mejor[hasta].is_none_or(|m| nuevo < m) {
                        mejor[hasta] = Some(nuevo);
                    }
                }
            }
        }
    }
    mejor
}

proptest! {
    #[test]
    fn es_la_mas_rapida(tramos in unos_tramos()) {
        prop_assume!(!tramos.is_empty());
        let red = construir(&tramos);
        let origen = tramos[0].0;
        let esperado = a_lo_bruto(&tramos, origen, u64::from);
        for nombre in red.estaciones() {
            let destino: usize = nombre.parse().unwrap();
            let ruta = red.ruta(&origen.to_string(), nombre, Criterio::Minutos).unwrap();
            prop_assert_eq!(ruta.map(|r| r.minutos), esperado[destino]);
        }
    }

    #[test]
    fn es_la_de_menos_tramos(tramos in unos_tramos()) {
        prop_assume!(!tramos.is_empty());
        let red = construir(&tramos);
        let origen = tramos[0].0;
        let esperado = a_lo_bruto(&tramos, origen, |_| 1);
        for nombre in red.estaciones() {
            let destino: usize = nombre.parse().unwrap();
            let ruta = red.ruta(&origen.to_string(), nombre, Criterio::Paradas).unwrap();
            prop_assert_eq!(ruta.map(|r| r.paradas.len() as u64 - 1), esperado[destino]);
        }
    }

    #[test]
    fn el_camino_se_puede_recorrer(tramos in unos_tramos()) {
        prop_assume!(!tramos.is_empty());
        let red = construir(&tramos);
        let origen = tramos[0].0.to_string();
        for nombre in red.estaciones() {
            let Some(ruta) = red.ruta(&origen, nombre, Criterio::Minutos).unwrap() else {
                continue;
            };
            prop_assert_eq!(ruta.paradas.first(), Some(&origen.as_str()));
            prop_assert_eq!(ruta.paradas.last(), Some(&nombre.as_str()));
            let mut total = 0;
            for par in ruta.paradas.windows(2) {
                let minutos = tramos
                    .iter()
                    .filter(|(a, b, _)| {
                        let (a, b) = (a.to_string(), b.to_string());
                        (a == par[0] && b == par[1]) || (a == par[1] && b == par[0])
                    })
                    .map(|t| u64::from(t.2))
                    .min();
                prop_assert!(minutos.is_some(), "no hay tramo {par:?}");
                total += minutos.unwrap_or(0);
            }
            prop_assert_eq!(total, ruta.minutos);
        }
    }
}
