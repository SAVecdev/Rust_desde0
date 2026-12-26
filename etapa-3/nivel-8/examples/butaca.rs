use std::sync::{Barrier, Mutex};
use std::thread;

struct Sala {
    libres: Mutex<u32>,
}

impl Sala {
    fn quedan(&self) -> u32 {
        *self.libres.lock().unwrap()
    }

    fn ocupar(&self) {
        let mut l = self.libres.lock().unwrap();
        *l = l.saturating_sub(1);
    }

    fn reservar(&self) -> bool {
        let mut l = self.libres.lock().unwrap();
        if *l == 0 {
            return false;
        }
        *l -= 1;
        true
    }
}

fn main() {
    let cita = Barrier::new(2);
    let sala = Sala {
        libres: Mutex::new(1),
    };
    let mal: usize = thread::scope(|s| {
        let hilos: Vec<_> = (0..2)
            .map(|_| {
                s.spawn(|| {
                    let hay = sala.quedan() > 0;
                    cita.wait();
                    if hay {
                        sala.ocupar();
                    }
                    hay
                })
            })
            .collect();
        hilos
            .into_iter()
            .map(|h| usize::from(h.join().unwrap()))
            .sum()
    });
    println!("Mirar y luego ocupar: {mal} entradas para 1 butaca");

    let sala = Sala {
        libres: Mutex::new(1),
    };
    let bien: usize = thread::scope(|s| {
        let hilos: Vec<_> = (0..2).map(|_| s.spawn(|| sala.reservar())).collect();
        hilos
            .into_iter()
            .map(|h| usize::from(h.join().unwrap()))
            .sum()
    });
    println!("Reservar de una vez:  {bien} entrada");
}
