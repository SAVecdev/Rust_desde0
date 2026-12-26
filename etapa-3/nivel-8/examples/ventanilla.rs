use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    let (tx, rx) = mpsc::sync_channel(2);
    let inicio = Instant::now();

    let sala = thread::spawn(move || {
        for n in 1..=5 {
            tx.send(n).unwrap();
            let decimas = inicio.elapsed().as_millis() / 100;
            println!("sala: dejo el {n} en la décima {decimas}");
        }
    });

    for pedido in rx {
        thread::sleep(Duration::from_millis(200));
        println!("                                 cocina: listo el {pedido}");
    }
    sala.join().unwrap();
}
