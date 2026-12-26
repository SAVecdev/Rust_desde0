use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

// Escrito con índices a propósito, para comparar.
#[allow(clippy::needless_range_loop)]
fn con_indices(v: &[u32], limite: u32) -> usize {
    let mut n = 0;
    for i in 0..v.len() {
        if v[i] > limite {
            n += 1;
        }
    }
    n
}

fn con_iterador(v: &[u32], limite: u32) -> usize {
    v.iter().filter(|x| **x > limite).count()
}

fn mayores(c: &mut Criterion) {
    let v: Vec<u32> = (0..10_000)
        .map(|i: u32| i.wrapping_mul(2_654_435_761))
        .collect();
    let mut grupo = c.benchmark_group("mayores");
    grupo.bench_function("índices", |b| {
        b.iter(|| con_indices(black_box(&v), black_box(1 << 31)))
    });
    grupo.bench_function("iterador", |b| {
        b.iter(|| con_iterador(black_box(&v), black_box(1 << 31)))
    });
    grupo.finish();
}

criterion_group!(grupo, mayores);
criterion_main!(grupo);
