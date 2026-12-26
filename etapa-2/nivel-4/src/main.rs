use inventario::{ErrorInventario, Inventario, Orden};
use std::io;

fn euros(centimos: u64) -> String {
    format!("{}.{:02} €", centimos / 100, centimos % 100)
}

fn listado(inv: &Inventario) -> String {
    let mut texto = String::new();
    for p in inv.productos() {
        texto.push_str(&format!(
            "{:<12}{:>6}{:>12}\n",
            p.nombre(),
            p.unidades(),
            euros(u64::from(p.precio()))
        ));
    }
    texto.push_str(&format!("Valor total: {}", euros(inv.valor_total())));
    texto
}

fn ejecutar(inv: &mut Inventario, orden: &Orden) -> Result<String, ErrorInventario> {
    match orden {
        Orden::Alta { nombre, precio } => {
            inv.alta(nombre, *precio)?;
            Ok(format!("Alta de {nombre}"))
        }
        Orden::Entrada { nombre, cantidad } => {
            let quedan = inv.entrada(nombre, *cantidad)?;
            Ok(format!("{nombre}: ahora hay {quedan}"))
        }
        Orden::Salida { nombre, cantidad } => {
            let quedan = inv.salida(nombre, *cantidad)?;
            Ok(format!("{nombre}: quedan {quedan}"))
        }
        Orden::Listar => Ok(listado(inv)),
        Orden::Ayuda => Ok(String::from(
            "alta NOMBRE PRECIO | entrada NOMBRE N | salida NOMBRE N | listar | salir",
        )),
        Orden::Salir => Ok(String::from("Hasta luego")),
    }
}

fn main() -> io::Result<()> {
    let mut inv = Inventario::nuevo();
    println!("Inventario. Escribe «ayuda» para ver las órdenes.");
    loop {
        let mut linea = String::new();
        if io::stdin().read_line(&mut linea)? == 0 {
            break;
        }
        let orden = match Orden::leer(&linea) {
            Ok(orden) => orden,
            Err(e) => {
                println!("{}", e.mensaje());
                continue;
            }
        };
        match ejecutar(&mut inv, &orden) {
            Ok(respuesta) => println!("{respuesta}"),
            Err(e) => println!("{}", e.mensaje()),
        }
        if orden == Orden::Salir {
            break;
        }
    }
    Ok(())
}
