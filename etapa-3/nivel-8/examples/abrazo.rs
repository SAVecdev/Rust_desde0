use std::sync::{Arc, Barrier, Mutex, mpsc};
use std::thread;
use std::time::Duration;

fn transferir(de: &Mutex<i64>, a: &Mutex<i64>, importe: i64, cita: &Barrier) {
    let mut origen = de.lock().unwrap();
    cita.wait();
    let mut destino = a.lock().unwrap();
    *origen -= importe;
    *destino += importe;
}

fn main() {
    let ana = Arc::new(Mutex::new(100));
    let luis = Arc::new(Mutex::new(100));
    let cita = Arc::new(Barrier::new(2));
    let (tx, rx) = mpsc::channel();

    for (de, a) in [(&ana, &luis), (&luis, &ana)] {
        let (de, a, cita, tx) = (Arc::clone(de), Arc::clone(a), Arc::clone(&cita), tx.clone());
        thread::spawn(move || {
            transferir(&de, &a, 10, &cita);
            tx.send(()).unwrap();
        });
    }

    match rx.recv_timeout(Duration::from_millis(500)) {
        Ok(()) => println!("Hecho"),
        Err(_) => println!("Nadie avanza: cada uno tiene lo que el otro necesita"),
    }
}
