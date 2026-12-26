use efecto::{Ajustes, Pintor, ciudad};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let pintor = pollster::block_on(Pintor::nuevo())?;
    println!("pinta: {}", pintor.nombre);
    let orilla = 0.62;
    let piezas = ciudad(orilla);
    println!("{} piezas en una sola orden de dibujo", piezas.len());
    for (nombre, fuerza) in [("calma.png", 0.0), ("ondas.png", 0.07)] {
        let ajustes = Ajustes {
            tiempo: 0.0,
            orilla,
            fuerza,
            hueco: 0.0,
        };
        pintor.pintar(960, 540, &piezas, ajustes)?.save(nombre)?;
        println!("guardada {nombre}");
    }
    Ok(())
}
