fn responder(linea: &str) -> String {
    let partes: Vec<&str> = linea.split_whitespace().collect();
    match partes.as_slice() {
        [] => String::from("No has escrito nada"),
        ["listar"] => String::from("Aquí irá la lista"),
        ["entrada", nombre, cantidad] => format!("Entran {cantidad} de {nombre}"),
        ["salida", nombre, cantidad] => format!("Salen {cantidad} de {nombre}"),
        ["salida", nombre] => format!("¿Cuántas unidades de {nombre}?"),
        [orden, ..] => format!("No entiendo «{orden}»"),
    }
}

fn main() {
    for linea in [
        "salida clavo 30",
        "listar",
        "salida clavo",
        "",
        "bailar un tango",
    ] {
        println!("{}", responder(linea));
    }
}
