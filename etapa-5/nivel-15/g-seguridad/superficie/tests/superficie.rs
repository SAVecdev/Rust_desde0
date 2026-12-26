use std::path::Path;
use superficie::{PISTAS, revisar};

#[test]
fn encuentra_lo_que_hay_en_el_paquete_de_muestra() {
    let informe = revisar(Path::new("../para-revisar")).unwrap();
    let cuantos = |nombre: &str| {
        informe
            .hallazgos
            .iter()
            .filter(|h| PISTAS[h.pista].nombre == nombre)
            .count()
    };
    assert_eq!(informe.al_compilar, ["build.rs"]);
    assert_eq!(cuantos("código inseguro"), 1);
    assert_eq!(cuantos("archivos"), 1);
    assert_eq!(cuantos("red"), 0);
}

#[test]
fn un_comentario_no_es_codigo() {
    let informe = revisar(Path::new("../para-revisar")).unwrap();
    assert!(informe.hallazgos.iter().all(|h| !h.texto.starts_with("//")));
}
