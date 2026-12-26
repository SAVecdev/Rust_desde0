use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

struct Aforo {
    dentro: AtomicU32,
    limite: u32,
}

impl Aforo {
    fn entrar(&self) -> bool {
        self.dentro
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
                (n < self.limite).then_some(n + 1)
            })
            .is_ok()
    }
}

fn main() {
    let sala = Aforo {
        dentro: AtomicU32::new(0),
        limite: 100,
    };
    let entran: usize = thread::scope(|s| {
        let puertas: Vec<_> = (0..4)
            .map(|_| s.spawn(|| (0..50).filter(|_| sala.entrar()).count()))
            .collect();
        puertas.into_iter().map(|p| p.join().unwrap()).sum()
    });
    println!("Lo intentan 200 y entran {entran}");
}
