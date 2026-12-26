#[derive(Debug)]
struct Venta {
    producto: &'static str,
    unidades: u32,
    precio: u32,
}

fn main() {
    let ventas = [
        Venta {
            producto: "clavo",
            unidades: 100,
            precio: 5,
        },
        Venta {
            producto: "taladro",
            unidades: 1,
            precio: 5990,
        },
        Venta {
            producto: "clavo",
            unidades: 40,
            precio: 5,
        },
        Venta {
            producto: "tuerca",
            unidades: 0,
            precio: 8,
        },
    ];

    let total: u32 = ventas.iter().map(|v| v.unidades * v.precio).sum();
    println!("Total: {total}");

    let grandes: Vec<&str> = ventas
        .iter()
        .filter(|v| v.unidades * v.precio >= 500)
        .map(|v| v.producto)
        .collect();
    println!("Ventas grandes: {grandes:?}");

    let clavos: u32 = ventas
        .iter()
        .filter(|v| v.producto == "clavo")
        .map(|v| v.unidades)
        .sum();
    println!("Clavos: {clavos}");

    let mayor = ventas.iter().max_by_key(|v| v.unidades * v.precio);
    println!("La mejor: {:?}", mayor.map(|v| v.producto));
}
