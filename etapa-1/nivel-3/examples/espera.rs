fn main() {
    let mut espera: Vec<String> = Vec::new();
    espera.push(String::from("Ana"));
    espera.push(String::from("Luis"));
    espera.push(String::from("Marta"));
    println!("{espera:?}, son {}", espera.len());

    let primera = espera.remove(0);
    println!("Pasa {primera}");

    if let Some(ultima) = espera.pop() {
        println!("Se marcha {ultima}");
    }

    match espera.get(5) {
        Some(nombre) => println!("En sexto lugar está {nombre}"),
        None => println!("No hay nadie en sexto lugar"),
    }

    for (i, nombre) in espera.iter().enumerate() {
        println!("{}. {nombre}", i + 1);
    }
}
