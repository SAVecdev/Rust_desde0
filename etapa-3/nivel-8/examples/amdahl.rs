fn ganancia(repartible: f64, hilos: f64) -> f64 {
    1.0 / ((1.0 - repartible) + repartible / hilos)
}

fn main() {
    println!("repartible    2 hilos   8 hilos  64 hilos   el techo");
    for p in [0.50, 0.80, 0.95, 0.99] {
        println!(
            "{:>9.0}% {:>9.1} {:>9.1} {:>9.1} {:>10.0}",
            p * 100.0,
            ganancia(p, 2.0),
            ganancia(p, 8.0),
            ganancia(p, 64.0),
            1.0 / (1.0 - p)
        );
    }
}
