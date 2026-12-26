#[derive(Debug, Clone, PartialEq, Eq)]
enum ErrorVenta {
    NoExiste,
    SinUnidades { pedidas: u32, quedan: u32 },
    Cerrado,
}

impl ErrorVenta {
    fn mensaje(&self) -> String {
        match self {
            ErrorVenta::NoExiste => String::from("Ese producto no está en el catálogo"),
            ErrorVenta::SinUnidades { pedidas, quedan } => {
                format!("Pides {pedidas} y solo quedan {quedan}")
            }
            ErrorVenta::Cerrado => String::from("La tienda abre a las nueve"),
        }
    }
}

fn vender(existencias: Option<u32>, pedidas: u32, hora: u32) -> Result<u32, ErrorVenta> {
    if hora < 9 {
        return Err(ErrorVenta::Cerrado);
    }
    let quedan = existencias.ok_or(ErrorVenta::NoExiste)?;
    quedan
        .checked_sub(pedidas)
        .ok_or(ErrorVenta::SinUnidades { pedidas, quedan })
}

fn main() {
    let intentos = [
        (Some(10), 4, 12),
        (Some(3), 4, 12),
        (None, 1, 12),
        (Some(10), 1, 7),
    ];
    for (existencias, pedidas, hora) in intentos {
        match vender(existencias, pedidas, hora) {
            Ok(quedan) => println!("Vendido, quedan {quedan}"),
            Err(ErrorVenta::SinUnidades { pedidas, quedan }) => {
                println!("Encargo automático de {}", pedidas - quedan);
            }
            Err(e) => println!("{}", e.mensaje()),
        }
    }
}
