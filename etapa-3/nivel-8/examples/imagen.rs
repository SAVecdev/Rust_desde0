use rayon::prelude::*;
use std::time::{Duration, Instant};

const ANCHO: usize = 1600;
const ALTO: usize = 1200;
const RADIO: usize = 4;

fn punto(imagen: &[u8], x: usize, y: usize) -> u8 {
    let (mut suma, mut vistos) = (0_u32, 0_u32);
    for v in y.saturating_sub(RADIO)..=(y + RADIO).min(ALTO - 1) {
        for u in x.saturating_sub(RADIO)..=(x + RADIO).min(ANCHO - 1) {
            suma += u32::from(imagen[v * ANCHO + u]);
            vistos += 1;
        }
    }
    (suma / vistos) as u8
}

fn en_orden(imagen: &[u8]) -> Vec<u8> {
    (0..ANCHO * ALTO)
        .map(|i| punto(imagen, i % ANCHO, i / ANCHO))
        .collect()
}

fn en_paralelo(imagen: &[u8]) -> Vec<u8> {
    (0..ANCHO * ALTO)
        .into_par_iter()
        .map(|i| punto(imagen, i % ANCHO, i / ANCHO))
        .collect()
}

fn cronometrar<T>(trabajo: impl Fn() -> T) -> (T, Duration) {
    let reloj = Instant::now();
    let resultado = trabajo();
    (resultado, reloj.elapsed())
}

fn main() {
    let imagen: Vec<u8> = (0..ANCHO * ALTO).map(|i| (i * 31 % 251) as u8).collect();
    let (uno, t1) = cronometrar(|| en_orden(&imagen));
    let (varios, tn) = cronometrar(|| en_paralelo(&imagen));
    println!("¿Misma imagen? {}", uno == varios);
    println!("En orden:    {t1:.1?}");
    println!(
        "En paralelo: {tn:.1?} con {} hilos",
        rayon::current_num_threads()
    );
}
