use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    let paquete = Mutex::new(None);
    let mut miradas = 0_u64;
    thread::scope(|s| {
        s.spawn(|| {
            thread::sleep(Duration::from_millis(100));
            *paquete.lock().unwrap() = Some("libro");
        });
        let inicio = Instant::now();
        loop {
            miradas += 1;
            if let Some(p) = *paquete.lock().unwrap() {
                println!("Llegó el {p} a los {:.0?}", inicio.elapsed());
                break;
            }
        }
    });
    println!("¿He mirado más de mil veces? {}", miradas > 1000);
}
