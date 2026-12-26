use catalogo::{Catalogo, ErrorLibro, Libro, claves};
use std::error::Error;

fn libro(linea: &str) -> Libro {
    linea.parse().unwrap()
}

fn fondo() -> Catalogo {
    [
        "El faro del norte; Ana Ruiz; 1998; novela, mar",
        "Cartas al faro; Luis Gil; 2015; poesía, mar",
        "La última página; Ana Ruiz; 2021; novela",
    ]
    .into_iter()
    .map(libro)
    .collect()
}

fn titulos(libros: &[&Libro]) -> Vec<String> {
    libros.iter().map(|l| l.titulo.clone()).collect()
}

#[test]
fn lee_un_libro() {
    let l = libro(" El faro ;Ana Ruiz; 1998; Novela, , Mar ");
    assert_eq!(l.titulo, "El faro");
    assert_eq!(l.temas, ["novela", "mar"]);
    assert_eq!(l.to_string(), "El faro, de Ana Ruiz (1998)");
}

#[test]
fn explica_los_errores() {
    let error = |linea: &str| linea.parse::<Libro>().unwrap_err();
    assert_eq!(error("solo un título"), ErrorLibro::Campos(1));
    assert_eq!(error("; Ana; 1998;"), ErrorLibro::Vacio("el título"));
    assert!(error("Faro; Ana; hace mucho; mar").source().is_some());
}

#[test]
fn las_claves_ignoran_tildes_y_signos() {
    let c: Vec<String> = claves("¡La ÚLTIMA página!").collect();
    assert_eq!(c, ["la", "ultima", "pagina"]);
}

#[test]
fn busca_por_titulo_y_por_autor() {
    let c = fondo();
    assert_eq!(
        titulos(&c.buscar("FARO")),
        ["El faro del norte", "Cartas al faro"]
    );
    assert_eq!(titulos(&c.buscar("ruiz ultima")), ["La última página"]);
}

#[test]
fn todas_las_palabras_deben_estar() {
    let c = fondo();
    assert!(c.buscar("faro submarino").is_empty());
    assert!(c.buscar("  ").is_empty());
}

#[test]
fn filtra_con_cualquier_condicion() {
    let c = fondo();
    assert_eq!(c.filtrar(|l| l.ano > 2000).count(), 2);
}

#[test]
fn cuenta_los_temas_en_orden() {
    let c = fondo();
    let temas: Vec<_> = c.temas().into_iter().collect();
    assert_eq!(temas, [("mar", 2), ("novela", 2), ("poesía", 1)]);
}

#[test]
fn el_indice_dice_lo_mismo_que_mirar_todos() {
    let c = fondo();
    for palabra in ["faro", "ana", "gil", "norte", "nada"] {
        let lentos: Vec<&Libro> = c
            .filtrar(|l| claves(&format!("{} {}", l.titulo, l.autor)).any(|p| p == palabra))
            .collect();
        assert_eq!(c.buscar(palabra), lentos);
    }
}
