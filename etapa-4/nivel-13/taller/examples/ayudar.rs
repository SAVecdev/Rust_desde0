//! Lo que cambia cuando el compilador sabe un poco más.

use std::hint::black_box;
use std::time::Instant;

/// Pocos datos muchas veces: caben en la caché más rápida, y así se mide el
/// cálculo y no la memoria.
const VUELTAS: u32 = 200;
const DATOS: u32 = 2000;

fn medir<T>(nombre: &str, mut f: impl FnMut() -> T) {
    let mejor = (0..25)
        .map(|_| {
            let antes = Instant::now();
            for _ in 0..VUELTAS {
                black_box(f());
            }
            antes.elapsed()
        })
        .min()
        .expect("hay veinticinco");
    println!(
        "{nombre:<28}{:>7.2} µs",
        mejor.as_secs_f64() * 1e6 / f64::from(VUELTAS)
    );
}

/// Una comprobación de límites por lectura: no sabe que son iguales.
#[inline(never)]
fn mezclar_indices(a: &[f32], b: &[f32], salida: &mut [f32]) {
    for i in 0..a.len() {
        salida[i] = a[i] * 0.3 + b[i] * 0.7;
    }
}

/// Se comprueba una vez, al principio.
#[inline(never)]
fn mezclar_recortando(a: &[f32], b: &[f32], salida: &mut [f32]) {
    let n = a.len();
    let (b, salida) = (&b[..n], &mut salida[..n]);
    for i in 0..n {
        salida[i] = a[i] * 0.3 + b[i] * 0.7;
    }
}

#[inline(never)]
fn mezclar_zip(a: &[f32], b: &[f32], salida: &mut [f32]) {
    for ((s, a), b) in salida.iter_mut().zip(a).zip(b) {
        *s = a * 0.3 + b * 0.7;
    }
}

#[inline(never)]
fn sumar(v: &[f32]) -> f32 {
    v.iter().sum()
}

/// Permite reordenar las sumas, así que puede hacer varias a la vez.
#[inline(never)]
fn sumar_en_cualquier_orden(v: &[f32]) -> f32 {
    v.iter().fold(0.0, |s, x| s.algebraic_add(*x))
}

fn main() {
    let a: Vec<f32> = (0..DATOS).map(|i| i as f32 * 0.5).collect();
    let b = a.clone();
    let mut s = vec![0.0; a.len()];
    medir("mezclar, índices", || {
        mezclar_indices(black_box(&a), black_box(&b), &mut s);
    });
    medir("mezclar, recortando antes", || {
        mezclar_recortando(black_box(&a), black_box(&b), &mut s);
    });
    medir("mezclar, zip", || {
        mezclar_zip(black_box(&a), black_box(&b), &mut s);
    });
    medir("sumar f32", || sumar(black_box(&a)));
    medir("sumar en cualquier orden", || {
        sumar_en_cualquier_orden(black_box(&a))
    });
}
