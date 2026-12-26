use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

fn main() {
    let parar = AtomicBool::new(false);
    let vueltas = thread::scope(|s| {
        let trabajador = s.spawn(|| {
            let mut vueltas = 0_u64;
            while !parar.load(Ordering::Relaxed) {
                vueltas += 1;
                thread::sleep(Duration::from_millis(1));
            }
            vueltas
        });
        thread::sleep(Duration::from_millis(50));
        parar.store(true, Ordering::Relaxed);
        trabajador.join().unwrap()
    });
    println!("¿Ha trabajado y ha parado? {}", vueltas > 0);
}
