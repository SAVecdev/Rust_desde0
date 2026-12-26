//! Las pruebas que escribió el autor de la primera versión. Pasan todas.
use mensajes::{Dato, escribir, roto, sano};

fn ida_y_vuelta(d: Dato) {
    let mut b = Vec::new();
    escribir(&d, &mut b);
    assert_eq!(roto::leer(&b), Some(d.clone()));
    assert_eq!(sano::leer(&b), Ok(d));
}

#[test]
fn numeros() {
    ida_y_vuelta(Dato::Numero(0));
    ida_y_vuelta(Dato::Numero(-7));
}

#[test]
fn textos() {
    ida_y_vuelta(Dato::Texto(String::new()));
    ida_y_vuelta(Dato::Texto("piñón".into()));
}

#[test]
fn listas() {
    ida_y_vuelta(Dato::Lista(vec![Dato::Numero(1), Dato::Lista(vec![])]));
}

#[test]
fn un_mensaje_vacio_no_es_un_mensaje() {
    assert_eq!(roto::leer(b""), None);
}
