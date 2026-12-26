use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use registros::{bytes, generar, paralela, prestada, sencilla};
use std::thread;

fn versiones(c: &mut Criterion) {
    let texto = generar(200_000, 2026);
    let hilos = thread::available_parallelism().expect("hay al menos un hilo");
    let mut grupo = c.benchmark_group("versiones");
    grupo.sample_size(20);
    grupo.throughput(Throughput::Bytes(texto.len() as u64));
    grupo.bench_function("1 sencilla", |b| b.iter(|| sencilla(&texto)));
    grupo.bench_function("2 prestada", |b| b.iter(|| prestada(&texto)));
    grupo.bench_function("3 bytes", |b| b.iter(|| bytes(&texto)));
    grupo.bench_function(BenchmarkId::new("4 paralela", hilos), |b| {
        b.iter(|| paralela(&texto, hilos))
    });
    grupo.finish();
}

criterion_group!(grupo, versiones);
criterion_main!(grupo);
