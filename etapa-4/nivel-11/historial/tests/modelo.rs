//! `Historial` debe comportarse igual que una versión tonta y segura.

use historial::Historial;
use proptest::prelude::*;
use std::collections::VecDeque;

const N: usize = 4;

#[derive(Debug, Clone)]
enum Orden {
    Apuntar(String),
    Sacar,
    Limpiar,
}

fn orden() -> impl Strategy<Value = Orden> {
    prop_oneof![
        6 => "[a-z]{0,3}".prop_map(Orden::Apuntar),
        3 => Just(Orden::Sacar),
        1 => Just(Orden::Limpiar),
    ]
}

proptest! {
    #[test]
    fn hace_lo_mismo_que_una_cola(ordenes in prop::collection::vec(orden(), 0..60)) {
        let mut mio: Historial<String, N> = Historial::nuevo();
        let mut tonto: VecDeque<String> = VecDeque::new();
        for orden in ordenes {
            match orden {
                Orden::Apuntar(s) => {
                    let perdido = if tonto.len() == N { tonto.pop_front() } else { None };
                    tonto.push_back(s.clone());
                    prop_assert_eq!(mio.apuntar(s), perdido);
                }
                Orden::Sacar => prop_assert_eq!(mio.sacar(), tonto.pop_front()),
                Orden::Limpiar => {
                    mio.limpiar();
                    tonto.clear();
                }
            }
            prop_assert_eq!(mio.largo(), tonto.len());
            prop_assert!(mio.iter().eq(&tonto));
            prop_assert!(mio.iter().rev().eq(tonto.iter().rev()));
            prop_assert_eq!(mio.ultimo(), tonto.back());
        }
    }
}
