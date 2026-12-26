#[derive(Debug, Clone, PartialEq, Default)]
struct Producto {
    nombre: String,
    precio: u32,
    unidades: u32,
}

fn main() {
    let clavo = Producto {
        nombre: String::from("Clavo"),
        precio: 5,
        unidades: 100,
    };
    let mut copia = clavo.clone();
    println!("¿Iguales? {}", clavo == copia);

    copia.precio = 6;
    println!("¿Y ahora? {}", clavo == copia);

    println!("{copia:?}");
    println!("{:#?}", Producto::default());
}
