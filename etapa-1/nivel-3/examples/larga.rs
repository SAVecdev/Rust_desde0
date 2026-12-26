fn mas_larga<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.chars().count() > a.chars().count() {
        b
    } else {
        a
    }
}

fn main() {
    let titulo = String::from("Fundamentos");
    let elegida;
    {
        let otro = String::from("Rust");
        let ganadora = mas_larga(&titulo, &otro);
        println!("Dentro: {ganadora}");
        elegida = ganadora.len();
    }
    println!("Fuera solo queda un número: {elegida}");
}
