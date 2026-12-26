#[derive(Debug, Clone, PartialEq)]
struct Producto {
    nombre: &'static str,
    precio: u32,
    unidades: u32,
}

fn elegir(lista: &[Producto], cumple: impl Fn(&Producto) -> bool) -> Vec<&'static str> {
    let mut elegidos = Vec::new();
    for p in lista {
        if cumple(p) {
            elegidos.push(p.nombre);
        }
    }
    elegidos
}

fn main() {
    let lista = [
        Producto {
            nombre: "clavo",
            precio: 5,
            unidades: 120,
        },
        Producto {
            nombre: "taladro",
            precio: 5990,
            unidades: 0,
        },
        Producto {
            nombre: "tuerca",
            precio: 8,
            unidades: 40,
        },
    ];
    let limite = 100;
    println!("{:?}", elegir(&lista, |p| p.precio < limite));
    println!("{:?}", elegir(&lista, |p| p.unidades == 0));
    println!("{:?}", elegir(&lista, |p| p.nombre.starts_with('t')));
}
