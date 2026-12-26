use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Default)]
struct Turnos {
    siguiente: u32,
    atendidos: Vec<u32>,
}

fn main() {
    let turnos = Arc::new(Mutex::new(Turnos::default()));

    let mostradores: Vec<_> = (0..3)
        .map(|_| {
            let turnos = Arc::clone(&turnos);
            thread::spawn(move || {
                for _ in 0..1000 {
                    let mut t = turnos.lock().unwrap();
                    t.siguiente += 1;
                    let numero = t.siguiente;
                    t.atendidos.push(numero);
                }
            })
        })
        .collect();
    for m in mostradores {
        m.join().unwrap();
    }

    let t = turnos.lock().unwrap();
    println!("Último turno: {}", t.siguiente);
    println!(
        "¿En orden y sin repetir? {}",
        t.atendidos.iter().copied().eq(1..=3000)
    );
}
