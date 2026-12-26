fn leer_linea(linea: &str) -> Option<(&str, u32)> {
    let (titulo, dias) = linea.split_once(';')?;
    let titulo = titulo.trim();
    if titulo.is_empty() {
        return None;
    }
    let dias = dias.trim().parse().ok()?;
    Some((titulo, dias))
}

fn mas_retrasado(texto: &str) -> Option<(&str, u32)> {
    let mut mejor: Option<(&str, u32)> = None;
    for linea in texto.lines() {
        if let Some((titulo, dias)) = leer_linea(linea) {
            match mejor {
                Some((_, record)) if dias <= record => {}
                _ => mejor = Some((titulo, dias)),
            }
        }
    }
    mejor
}

fn multa(dias: u32) -> u32 {
    dias.saturating_mul(10).min(100)
}

fn main() {
    let texto = "Rust desde cero; 3\nCocina fácil; 0\nlínea estropeada\nEl faro; 12\n";
    match mas_retrasado(texto) {
        Some((titulo, dias)) => {
            println!("{titulo}: {dias} días, multa de {} céntimos", multa(dias));
        }
        None => println!("No hay devoluciones válidas"),
    }
}

#[test]
fn lineas() {
    assert_eq!(leer_linea("El faro; 12"), Some(("El faro", 12)));
    assert_eq!(leer_linea("  El faro ;12 "), Some(("El faro", 12)));
    assert_eq!(leer_linea("El faro"), None);
    assert_eq!(leer_linea("El faro; mucho"), None);
    assert_eq!(leer_linea("; 3"), None);
}

#[test]
fn el_mayor() {
    assert_eq!(mas_retrasado("A; 1\nB; 5\nC; 5"), Some(("B", 5)));
    assert_eq!(mas_retrasado("A; 0"), Some(("A", 0)));
    assert_eq!(mas_retrasado(""), None);
}

#[test]
fn multas() {
    assert_eq!(multa(0), 0);
    assert_eq!(multa(10), 100);
    assert_eq!(multa(11), 100);
    assert_eq!(multa(u32::MAX), 100);
}
