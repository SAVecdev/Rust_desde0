use std::thread;
use std::time::Instant;

fn es_primo(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    (2..)
        .take_while(|d| d * d <= n)
        .all(|d| !n.is_multiple_of(d))
}

fn contar(desde: u32, hasta: u32) -> usize {
    (desde..hasta).filter(|n| es_primo(*n)).count()
}

fn main() {
    let reloj = Instant::now();
    let uno = contar(0, 4_000_000);
    println!("1 hilo:  {uno} primos en {:.2?}", reloj.elapsed());

    let reloj = Instant::now();
    let mut equipo = Vec::new();
    for i in 0..4 {
        let desde = i * 1_000_000;
        equipo.push(thread::spawn(move || contar(desde, desde + 1_000_000)));
    }
    let mut total = 0;
    for hilo in equipo {
        total += hilo.join().unwrap();
    }
    println!("4 hilos: {total} primos en {:.2?}", reloj.elapsed());
}
