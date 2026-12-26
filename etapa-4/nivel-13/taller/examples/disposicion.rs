//! El mismo trabajo con los datos colocados de otra manera.

use std::hint::black_box;
use std::time::Instant;

fn medir<T>(nombre: &str, mut f: impl FnMut() -> T) {
    let mejor = (0..15)
        .map(|_| {
            let antes = Instant::now();
            black_box(f());
            antes.elapsed()
        })
        .min()
        .expect("hay quince");
    println!("{nombre:<34}{:>8.2} ms", mejor.as_secs_f64() * 1e3);
}

struct Libro {
    precio: u32,
    // Lo que acompaña al precio en la vida real.
    _titulo: String,
    _autor: String,
    _isbn: [u8; 13],
}

fn main() {
    // 1. Una tabla recorrida por filas y por columnas.
    const N: usize = 4096;
    let tabla = vec![1_u32; N * N];
    let tabla = black_box(&tabla[..]);
    medir("por filas", || {
        let mut suma = 0;
        for fila in 0..N {
            for columna in 0..N {
                suma += tabla[fila * N + columna];
            }
        }
        suma
    });
    medir("por columnas", || {
        let mut suma = 0;
        for columna in 0..N {
            for fila in 0..N {
                suma += tabla[fila * N + columna];
            }
        }
        suma
    });

    // 2. Una lista de structs o una lista de precios.
    let libros: Vec<Libro> = (0..1_000_000)
        .map(|i| Libro {
            precio: i % 5000,
            _titulo: String::new(),
            _autor: String::new(),
            _isbn: [0; 13],
        })
        .collect();
    let precios: Vec<u32> = libros.iter().map(|l| l.precio).collect();
    println!("un libro ocupa {} bytes", size_of::<Libro>());
    let (libros, precios) = (black_box(&libros[..]), black_box(&precios[..]));
    medir("sumar precios, lista de libros", || {
        libros.iter().map(|l| u64::from(l.precio)).sum::<u64>()
    });
    medir("sumar precios, lista de precios", || {
        precios.iter().map(|p| u64::from(*p)).sum::<u64>()
    });

    // 3. Saltos que el procesador puede adivinar, o no.
    let mut datos: Vec<u32> = (0..1_000_000_u32)
        .map(|i| i.wrapping_mul(2_654_435_761) >> 24)
        .collect();
    let contar = |v: &[u32]| {
        let mut suma = 0_u64;
        for x in v {
            if *x >= 128 {
                // `black_box` obliga a que haya un salto de verdad.
                suma += u64::from(black_box(*x));
            }
        }
        suma
    };
    medir("condición, datos revueltos", || contar(black_box(&datos)));
    datos.sort_unstable();
    medir("condición, datos ordenados", || contar(black_box(&datos)));
}
