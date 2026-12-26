use propiedad::{contar, lineas_con, mas_larga, palabras};

const TEXTO: &str = "Rust no copia. ¡Rust presta!\nAprender Rust lleva tiempo.";

#[test]
fn separa_sin_signos() {
    assert_eq!(
        palabras("¡Hola, Río!  ¿Qué tal?"),
        ["Hola", "Río", "Qué", "tal"]
    );
    assert!(palabras("").is_empty());
    assert!(palabras(" ... ").is_empty());
}

#[test]
fn cuenta_sin_distinguir_mayusculas() {
    assert_eq!(contar(TEXTO, "rust"), 3);
    assert_eq!(contar(TEXTO, "Copia"), 1);
    assert_eq!(contar(TEXTO, "pre"), 0);
}

#[test]
fn elige_la_mas_larga() {
    assert_eq!(mas_larga(TEXTO), Some("Aprender"));
    assert_eq!(mas_larga("dos uno"), Some("dos"));
    assert_eq!(mas_larga("¡!"), None);
}

#[test]
fn localiza_las_lineas() {
    let encontradas = lineas_con(TEXTO, "lleva");
    assert_eq!(encontradas, [(2, "Aprender Rust lleva tiempo.")]);
    assert_eq!(lineas_con(TEXTO, "rust").len(), 2);
}

#[test]
fn no_copia_el_texto() {
    let texto = String::from(TEXTO);
    let inicio = texto.as_ptr() as usize;
    let fin = inicio + texto.len();
    for palabra in palabras(&texto) {
        let direccion = palabra.as_ptr() as usize;
        assert!(direccion >= inicio && direccion < fin);
    }
}
