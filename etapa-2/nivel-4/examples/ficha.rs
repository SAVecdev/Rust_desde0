struct Producto {
    nombre: String,
    precio: u32,
    unidades: u32,
}

fn main() {
    let mut tornillo = Producto {
        nombre: String::from("Tornillo"),
        precio: 12,
        unidades: 150,
    };
    println!("{} a {} céntimos", tornillo.nombre, tornillo.precio);

    tornillo.unidades -= 30;
    println!("Quedan {}", tornillo.unidades);

    let valor = tornillo.precio * tornillo.unidades;
    println!("Valen {valor} céntimos en total");
}
