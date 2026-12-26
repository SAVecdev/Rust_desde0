#![no_std]
#![no_main]

use nucleo::usuario::{dormir, salir};
use nucleo::{di, entrada, linea, tareas};

entrada!(principal);

const PROGRAMAS: &[tareas::Programa] = &[("ana", ana), ("luis", luis), ("glotona", glotona)];

fn principal() {
    linea!("reparto el procesador");
    tareas::repartir(PROGRAMAS, &["ana", "luis", "glotona"]);
    linea!("no queda nadie");
}

fn ana() -> ! {
    let mut x = 100;
    for _ in 0..3 {
        x += 1;
        di!("ana:  x = {x}, en {:p}", &x);
        dormir(300);
    }
    salir()
}

fn luis() -> ! {
    let mut x = 900;
    for _ in 0..3 {
        x -= 1;
        di!("luis: x = {x}, en {:p}", &x);
        dormir(300);
    }
    salir()
}

/// Trabaja sin descanso y sin ceder el turno a nadie.
fn glotona() -> ! {
    let mut n = 0u64;
    while n < 600_000_000 {
        n = core::hint::black_box(n + 1);
    }
    di!("glotona: por fin, {n}");
    salir()
}
