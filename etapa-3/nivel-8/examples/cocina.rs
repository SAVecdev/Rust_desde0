use std::sync::mpsc;
use std::thread;

struct Pedido {
    mesa: u32,
    plato: &'static str,
}

fn main() {
    let (ventanilla, cocina) = mpsc::channel::<Pedido>();

    let cocinero = thread::spawn(move || {
        let mut hechos = 0;
        for pedido in cocina {
            println!("Cocina: {} para la mesa {}", pedido.plato, pedido.mesa);
            hechos += 1;
        }
        println!("Cocina: no quedan pedidos, cierro");
        hechos
    });

    for (mesa, plato) in [(4, "tortilla"), (2, "sopa"), (4, "flan")] {
        ventanilla.send(Pedido { mesa, plato }).unwrap();
    }
    drop(ventanilla);

    println!("{} platos", cocinero.join().unwrap());
}
