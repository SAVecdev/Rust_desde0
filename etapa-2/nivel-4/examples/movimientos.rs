#[derive(Debug, Clone, PartialEq)]
enum Movimiento {
    Entrada(u32),
    Salida { unidades: u32, cliente: String },
    CambioDePrecio { antes: u32, despues: u32 },
    Recuento,
}

fn describir(m: &Movimiento) -> String {
    match m {
        Movimiento::Entrada(unidades) => format!("Entran {unidades}"),
        Movimiento::Salida { unidades, cliente } => {
            format!("Salen {unidades} para {cliente}")
        }
        Movimiento::CambioDePrecio { antes, despues } => {
            format!("El precio pasa de {antes} a {despues}")
        }
        Movimiento::Recuento => String::from("Se cuenta el almacén"),
    }
}

fn main() {
    let dia = vec![
        Movimiento::Entrada(100),
        Movimiento::Salida {
            unidades: 30,
            cliente: String::from("Ana"),
        },
        Movimiento::CambioDePrecio {
            antes: 5,
            despues: 6,
        },
        Movimiento::Recuento,
    ];
    for m in &dia {
        println!("{}", describir(m));
    }
}
