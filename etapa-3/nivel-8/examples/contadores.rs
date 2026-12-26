use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Instant;

const HILOS: u64 = 4;
const VECES: u64 = 5_000_000;

fn medir(nombre: &str, trabajo: impl Fn(u64) + Sync, total: impl FnOnce() -> u64) {
    let reloj = Instant::now();
    thread::scope(|s| {
        for _ in 0..HILOS {
            s.spawn(|| trabajo(VECES));
        }
    });
    println!("{nombre:<18} {:>9} en {:>7.1?}", total(), reloj.elapsed());
}

fn main() {
    let c = Mutex::new(0);
    medir(
        "Mutex",
        |n| (0..n).for_each(|_| *c.lock().unwrap() += 1),
        || *c.lock().unwrap(),
    );

    let c = AtomicU64::new(0);
    medir(
        "Atómico",
        |n| {
            (0..n).for_each(|_| {
                c.fetch_add(1, Ordering::Relaxed);
            })
        },
        || c.load(Ordering::Relaxed),
    );

    let c = AtomicU64::new(0);
    medir(
        "Cada uno lo suyo",
        |n| {
            let mut mio = 0_u64;
            (0..n).for_each(|i| mio += std::hint::black_box(i) / (i + 1) + 1);
            c.fetch_add(mio, Ordering::Relaxed);
        },
        || c.load(Ordering::Relaxed),
    );
}
