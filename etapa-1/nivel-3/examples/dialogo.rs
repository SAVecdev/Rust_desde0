fn sin_repetidos<'a>(nombres: &[&'a str]) -> Vec<&'a str> {
    let mut unicos = Vec::new();
    for nombre in nombres {
        if !unicos.contains(nombre) {
            unicos.push(*nombre);
        }
    }
    unicos
}

fn main() {
    let mut nombres = vec!["Ana", "Luis", "Ana", "Marta"];
    let unicos = sin_repetidos(&nombres);
    println!("Había {}, quedan {}", nombres.len(), unicos.len());
    nombres = unicos;
    println!("{nombres:?}");
}
