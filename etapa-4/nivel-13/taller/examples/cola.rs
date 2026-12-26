//! Un servidor simulado, sin reloj de verdad: siempre da lo mismo.

/// Números al azar repetibles, entre 0 y 1.
struct Azar(u64);

impl Azar {
    fn siguiente(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1_u64 << 53) as f64
    }

    /// Un tiempo con esta media. Muchos cortos y algunos muy largos.
    fn espera(&mut self, media: f64) -> f64 {
        -media * (1.0 - self.siguiente()).ln()
    }
}

/// El valor por debajo del cual está esa parte de los datos ordenados.
fn percentil(ordenados: &[f64], p: f64) -> f64 {
    let i = (ordenados.len() as f64 * p / 100.0).ceil() as usize;
    ordenados[i.clamp(1, ordenados.len()) - 1]
}

/// Lo que espera cada petición, en milisegundos, desde que llega hasta que
/// sale. Atenderla cuesta 10 ms de media.
fn simular(peticiones_por_segundo: f64) -> Vec<f64> {
    let mut azar = Azar(2026);
    let (mut llegada, mut libre) = (0.0_f64, 0.0_f64);
    let mut tardanzas: Vec<f64> = (0..200_000)
        .map(|_| {
            llegada += azar.espera(1000.0 / peticiones_por_segundo);
            libre = libre.max(llegada) + azar.espera(10.0);
            libre - llegada
        })
        .collect();
    tardanzas.sort_by(f64::total_cmp);
    tardanzas
}

fn main() {
    println!(
        "{:>5} {:>8} {:>8} {:>8} {:>8}",
        "uso", "media", "p50", "p99", "p99,9"
    );
    for uso in [10, 50, 70, 80, 90, 95, 99] {
        let t = simular(f64::from(uso));
        let media = t.iter().sum::<f64>() / t.len() as f64;
        let [p50, p99, p999] = [50.0, 99.0, 99.9].map(|p| percentil(&t, p));
        println!("{uso:>4}% {media:>8.0} {p50:>8.0} {p99:>8.0} {p999:>8.0}");
    }
}
