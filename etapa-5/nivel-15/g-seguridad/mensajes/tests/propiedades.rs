//! Lo que debe cumplirse con cualquier mensaje, no solo con los nuestros.
use mensajes::sano::{Fallo, leer};
use mensajes::{Dato, escribir};
use proptest::prelude::*;

fn dato() -> impl Strategy<Value = Dato> {
    let hoja = prop_oneof![
        any::<i64>().prop_map(Dato::Numero),
        ".*".prop_map(Dato::Texto)
    ];
    hoja.prop_recursive(5, 60, 8, |d| {
        prop::collection::vec(d, 0..8).prop_map(Dato::Lista)
    })
}

proptest! {
    #[test]
    fn lo_escrito_se_lee_igual(d in dato()) {
        let mut b = Vec::new();
        escribir(&d, &mut b);
        prop_assert_eq!(leer(&b), Ok(d));
    }

    #[test]
    fn un_mensaje_cortado_nunca_vale(d in dato(), corte in any::<prop::sample::Index>()) {
        let mut b = Vec::new();
        escribir(&d, &mut b);
        b.truncate(corte.index(b.len()));
        prop_assert_eq!(leer(&b), Err(Fallo::Cortado));
    }
}

// Los casos que encontró el fuzzer se quedan aquí para siempre.
#[test]
fn casos_que_un_dia_rompieron_algo() {
    assert_eq!(leer(b"n"), Err(Fallo::Cortado));
    assert_eq!(leer(b"l\xff\xff\xff\xff"), Err(Fallo::Cortado));
    assert_eq!(leer(b"t\0\0\0\x01\xff"), Err(Fallo::TextoInvalido));
    assert_eq!(
        leer(&b"l\0\0\0\x01".repeat(100_000)),
        Err(Fallo::DemasiadoHondo)
    );
}
