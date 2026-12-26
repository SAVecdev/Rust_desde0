use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let trabajos: Vec<u64> = (1..=20).map(|n| n * 1000).collect();
    let siguiente = AtomicUsize::new(0);

    let partes: Vec<(usize, u64)> = thread::scope(|s| {
        let hilos: Vec<_> = (0..3)
            .map(|_| {
                s.spawn(|| {
                    let (mut hechos, mut suma) = (0, 0);
                    while let Some(n) = trabajos.get(siguiente.fetch_add(1, Ordering::Relaxed)) {
                        hechos += 1;
                        suma += (1..=*n).sum::<u64>();
                    }
                    (hechos, suma)
                })
            })
            .collect();
        hilos.into_iter().map(|h| h.join().unwrap()).collect()
    });

    println!(
        "Trabajos hechos: {}",
        partes.iter().map(|p| p.0).sum::<usize>()
    );
    println!("Suma: {}", partes.iter().map(|p| p.1).sum::<u64>());
}
