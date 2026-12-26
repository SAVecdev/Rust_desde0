use rayon::prelude::*;
use std::time::Instant;

fn main() {
    let pocos: Vec<u64> = (0..200).collect();
    let mut sumas = (0, 0);

    let reloj = Instant::now();
    for _ in 0..10_000 {
        sumas.0 += std::hint::black_box(&pocos).iter().sum::<u64>();
    }
    let uno = reloj.elapsed();

    let reloj = Instant::now();
    for _ in 0..10_000 {
        sumas.1 += std::hint::black_box(&pocos).par_iter().sum::<u64>();
    }
    let varios = reloj.elapsed();

    println!("¿Iguales? {}", sumas.0 == sumas.1);
    println!("¿Paralelo más lento? {}", varios > uno);
    println!("Unas {:.0} veces", varios.as_secs_f64() / uno.as_secs_f64());
}
