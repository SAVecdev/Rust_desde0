fn archivar(ficha: String) {
    println!("Archivada: {ficha}");
}

fn sellar(ficha: String) -> String {
    ficha + " [sellada]"
}

fn main() {
    let copias = 3;
    let total = copias;
    println!("Números: {copias} y {total}");

    let ficha = String::from("Inés, socia 7");
    let sellada = sellar(ficha);
    println!("De vuelta: {sellada}");

    let respaldo = sellada.clone();
    archivar(sellada);
    println!("Me queda: {respaldo}");
}
