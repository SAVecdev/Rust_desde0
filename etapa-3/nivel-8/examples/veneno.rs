use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

fn main() {
    let cuentas = Arc::new(Mutex::new((100, 0)));
    let otras = Arc::clone(&cuentas);
    let _ = thread::spawn(move || {
        let mut c = otras.lock().unwrap();
        c.0 -= 30;
        panic!("me caigo antes de sumar los 30 al otro lado");
    })
    .join();

    println!("¿Envenenado? {}", cuentas.is_poisoned());
    let c = cuentas.lock().unwrap_or_else(PoisonError::into_inner);
    println!("{c:?}, faltan {}", 100 - c.0 - c.1);
}
