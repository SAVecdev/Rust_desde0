//! Todas las versiones dan lo mismo que la sencilla, con cualquier texto.

use proptest::prelude::*;
use registros::{bytes, generar, paralela, prestada, sencilla};
use std::num::NonZeroUsize;

fn comprobar(texto: &str) {
    let esperado = sencilla(texto);
    assert_eq!(prestada(texto), esperado, "prestada: {texto:?}");
    assert_eq!(bytes(texto), esperado, "bytes: {texto:?}");
    for hilos in [1, 2, 7] {
        let hilos = NonZeroUsize::new(hilos).unwrap();
        assert_eq!(paralela(texto, hilos), esperado, "{hilos} hilos: {texto:?}");
    }
}

#[test]
fn la_sencilla_hace_lo_que_dice() {
    let r = sencilla("GET /a 200 10 5\r\nPOST /a 503 7 90\n\nGET /b 404 1 2\nbasura\n");
    assert_eq!(r.ilegibles, 1);
    let a = r.rutas["/a"];
    assert_eq!((a.peticiones, a.errores, a.bytes, a.maximo), (2, 1, 17, 90));
    assert_eq!(r.rutas.len(), 2);
}

#[test]
fn casos_escogidos() {
    for texto in [
        "",
        "\n",
        "\r\n\r",
        "GET /a 200 1 1",
        "GET /a 200 1 1\nGET /a 200 1 1",
        "GET  200 1 1",
        "GET /a +200 1 1",
        "GET /a 200 1 ",
        "GET /a 200  1",
        "GET /a 200 1 1 ",
        "GET /a 1000 1 1",
        "GET /a 0200 1 1",
        "GET /a 200 4294967295 4294967296",
        " /ñ 5 5 5",
        "GET /a 200 1 １",
    ] {
        comprobar(texto);
    }
}

#[test]
fn un_registro_grande() {
    let texto = generar(20_000, 7);
    assert_eq!(sencilla(&texto).ilegibles, 0);
    comprobar(&texto);
}

proptest! {
    /// Textos hechos con las piezas que más confunden a un analizador.
    #[test]
    fn con_piezas_al_azar(piezas in prop::collection::vec(
        prop_oneof![
            4 => Just(" ".to_string()), 2 => Just("\n".to_string()),
            1 => Just("\r".to_string()), 1 => Just("GET".to_string()),
            2 => "/[ab]", 4 => "[0-9]{1,11}", 1 => Just("+".to_string()),
            1 => "\\PC", 2 => Just("GET /a 200 1 1\n".to_string()),
        ], 0..60)) {
        comprobar(&piezas.concat());
    }
}
