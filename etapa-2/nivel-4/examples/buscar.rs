#[derive(Debug)]
struct Producto {
    nombre: String,
    unidades: u32,
}

fn buscar<'a>(lista: &'a [Producto], nombre: &str) -> Option<&'a Producto> {
    lista.iter().find(|p| p.nombre == nombre)
}

fn main() {
    let lista = [
        Producto {
            nombre: String::from("clavo"),
            unidades: 120,
        },
        Producto {
            nombre: String::from("tuerca"),
            unidades: 0,
        },
    ];
    for nombre in ["clavo", "tuerca", "martillo"] {
        match buscar(&lista, nombre) {
            Some(p) => println!("{nombre}: quedan {}", p.unidades),
            None => println!("{nombre}: no lo vendemos"),
        }
    }
}
