//! El mismo número de sumas, con distintas maneras de compartir.

use crossbeam_utils::CachePadded;
use std::hint::black_box;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::thread;
use std::time::Instant;

const HILOS: usize = 4;
const VUELTAS: u64 = 5_000_000;

/// Cada hilo repite `sumar` con su número. Mide el total.
fn medir(nombre: &str, sumar: impl Fn(usize) + Sync) {
    let antes = Instant::now();
    thread::scope(|s| {
        for hilo in 0..HILOS {
            let sumar = &sumar;
            s.spawn(move || {
                for _ in 0..VUELTAS {
                    sumar(hilo);
                }
            });
        }
    });
    println!(
        "{nombre:<30}{:>7.0} ms",
        antes.elapsed().as_secs_f64() * 1e3
    );
}

fn main() {
    let cerrojo = Mutex::new(0_u64);
    medir("un Mutex", |_| *cerrojo.lock().expect("sin pánicos") += 1);

    let comun = AtomicU64::new(0);
    medir("un átomo para todos", |_| {
        comun.fetch_add(1, Relaxed);
    });

    let juntos: [AtomicU64; HILOS] = Default::default();
    medir("un átomo por hilo, juntos", |hilo| {
        juntos[hilo].fetch_add(1, Relaxed);
    });

    let separados: [CachePadded<AtomicU64>; HILOS] = Default::default();
    medir("un átomo por hilo, separados", |hilo| {
        separados[hilo].fetch_add(1, Relaxed);
    });

    // Sin compartir nada hasta el final.
    let total = AtomicU64::new(0);
    let antes = Instant::now();
    thread::scope(|s| {
        for _ in 0..HILOS {
            s.spawn(|| {
                let mut propio = 0_u64;
                for _ in 0..VUELTAS {
                    propio = black_box(propio + 1);
                }
                total.fetch_add(propio, Relaxed);
            });
        }
    });
    println!(
        "{:<30}{:>7.0} ms",
        "variables propias",
        antes.elapsed().as_secs_f64() * 1e3
    );

    let suma = |v: &[AtomicU64]| v.iter().map(|x| x.load(Relaxed)).sum::<u64>();
    assert_eq!(comun.load(Relaxed), suma(&juntos));
    assert_eq!(total.load(Relaxed), suma(&juntos));
}
