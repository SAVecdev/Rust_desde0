fn primera(texto: &str) -> &str {
    match texto.find(' ') {
        Some(fin) => &texto[..fin],
        None => texto,
    }
}

fn main() {
    let frase = String::from("Ana compra pan");
    let palabra = primera(&frase);
    println!("[{palabra}] de {} bytes", palabra.len());
    println!("Misma dirección: {}", palabra.as_ptr() == frase.as_ptr());
    println!("Sola: [{}], vacía: [{}]", primera("Ana"), primera(""));

    let ventas = [4, 7, 0, 9];
    let centro = &ventas[1..3];
    println!("{centro:?}, suman {}", centro.iter().sum::<i32>());
}
