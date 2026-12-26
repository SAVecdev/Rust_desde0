//! Frases que deben ser verdad para cualquier dato, no solo para los nuestros.

use gastos::{Cuaderno, Dinero, Fecha, cargar, guardar};
use proptest::prelude::*;

fn un_cuaderno() -> impl Strategy<Value = Cuaderno> {
    let gasto = (1_u64..100_000, "[a-dA-D]{1,3}", ".{0,12}", 1_u8..=28);
    prop::collection::vec(gasto, 0..20).prop_map(|gastos| {
        let mut c = Cuaderno::nuevo();
        for (centimos, categoria, nota, dia) in gastos {
            let fecha: Fecha = format!("2026-02-{dia:02}").parse().unwrap();
            c.anadir(fecha, Dinero::centimos(centimos), &categoria, &nota)
                .unwrap();
        }
        c
    })
}

proptest! {
    #[test]
    fn un_importe_sobrevive_al_viaje(n in any::<u64>()) {
        let dinero = Dinero::centimos(n);
        let texto = dinero.to_string();
        let leido: Dinero = texto.trim_end_matches(" €").parse().unwrap();
        prop_assert_eq!(leido, dinero);
    }

    #[test]
    fn leer_un_importe_nunca_entra_en_panico(texto in ".*") {
        let _ = texto.parse::<Dinero>();
        let _ = texto.parse::<Fecha>();
    }

    #[test]
    fn las_categorias_suman_el_total(c in un_cuaderno()) {
        let suma: Dinero = c.resumen(|_| true).into_values().sum();
        prop_assert_eq!(suma, c.total(|_| true));
    }

    #[test]
    fn lo_guardado_es_lo_que_habia(c in un_cuaderno()) {
        let ruta = std::env::temp_dir().join(format!("gastos-prop-{}.json", std::process::id()));
        guardar(&ruta, &c).unwrap();
        prop_assert_eq!(cargar(&ruta).unwrap(), c);
        std::fs::remove_file(&ruta).unwrap();
    }
}
