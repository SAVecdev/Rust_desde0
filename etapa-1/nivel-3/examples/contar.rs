fn vocales(texto: &str) -> usize {
    let mut total = 0;
    for c in texto.chars() {
        if "aeiouáéíóúü".contains(c.to_ascii_lowercase()) {
            total += 1;
        }
    }
    total
}

fn main() {
    let titulo = String::from("La propiedad en Rust");
    let primera = &titulo;
    let segunda = &titulo;
    println!("Vocales: {}", vocales(&titulo));
    println!("Dos lectores: {} y {}", primera.len(), segunda.len());
    println!("Sigue siendo mío: {titulo}");
}
