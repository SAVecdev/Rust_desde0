use std::sync::{Condvar, Mutex};
use std::thread;
use std::time::Duration;

struct Buzon {
    paquete: Mutex<Option<&'static str>>,
    timbre: Condvar,
}

fn main() {
    let buzon = Buzon {
        paquete: Mutex::new(None),
        timbre: Condvar::new(),
    };
    thread::scope(|s| {
        s.spawn(|| {
            thread::sleep(Duration::from_millis(100));
            *buzon.paquete.lock().unwrap() = Some("libro");
            buzon.timbre.notify_one();
        });

        let mut p = buzon.paquete.lock().unwrap();
        let mut despertares = 0;
        while p.is_none() {
            p = buzon.timbre.wait(p).unwrap();
            despertares += 1;
        }
        println!(
            "Llegó el {} y he despertado pocas veces: {}",
            p.unwrap(),
            despertares < 5
        );
    });
}
