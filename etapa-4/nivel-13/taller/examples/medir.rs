//! Un medidor pequeño, para ver qué hace uno de verdad por dentro.

use std::hint::black_box;
use std::time::{Duration, Instant};

/// Mide `f` muchas veces y enseña cómo se reparten los tiempos.
fn medir<T>(nombre: &str, mut f: impl FnMut() -> T) {
    // Cuántas vueltas hacen falta para que el reloj no estorbe.
    let mut vueltas = 1_u32;
    while cronometrar(vueltas, &mut f) < Duration::from_millis(2) {
        vueltas *= 2;
    }
    let mut tiempos: Vec<f64> = (0..101)
        .map(|_| cronometrar(vueltas, &mut f).as_nanos() as f64 / f64::from(vueltas))
        .collect();
    tiempos.sort_by(f64::total_cmp);
    println!(
        "{nombre:<16} mejor {:>8.1}  mediana {:>8.1}  peor {:>8.1} ns",
        tiempos[0], tiempos[50], tiempos[100]
    );
}

fn cronometrar<T>(vueltas: u32, f: &mut impl FnMut() -> T) -> Duration {
    let antes = Instant::now();
    for _ in 0..vueltas {
        black_box(f());
    }
    antes.elapsed()
}

fn main() {
    let v: Vec<u64> = (0..1000).collect();
    let suma = |v: &[u64]| v.iter().map(|x| x * x).sum::<u64>();
    medir("sin proteger", || suma(&[1, 2, 3, 4]));
    medir("protegido", || suma(black_box(&[1, 2, 3, 4])));
    medir("mil elementos", || suma(black_box(&v)));
    medir("mil otra vez", || suma(black_box(&v)));
}
