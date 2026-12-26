//! Encontrar la recta que mejor pasa por unos puntos, a tientas.

/// Grados que hace y helados que se venden. La verdad es: 3 por grado, menos 20.
const DATOS: [(f64, f64); 6] = [
    (12.0, 17.0),
    (16.0, 27.0),
    (20.0, 41.0),
    (24.0, 51.0),
    (28.0, 65.0),
    (32.0, 75.0),
];

fn error(a: f64, b: f64) -> f64 {
    DATOS
        .iter()
        .map(|(x, y)| (a * x + b - y).powi(2))
        .sum::<f64>()
        / DATOS.len() as f64
}

fn main() {
    for ritmo in [0.0001, 0.001, 0.003] {
        let (mut a, mut b) = (0.0, 0.0);
        println!("ritmo {ritmo}");
        for vuelta in 0..=20_000 {
            if [0, 1, 2, 10, 1000, 20_000].contains(&vuelta) {
                println!(
                    "  vuelta {vuelta:>5}: y = {a:.2}x + {b:.2}   error {:.2}",
                    error(a, b)
                );
            }
            if error(a, b) > 1e9 {
                println!("  se ha ido al infinito");
                break;
            }
            // La cuesta: hacia dónde crece el error, y cuánto.
            let n = DATOS.len() as f64;
            let cuesta_a = DATOS
                .iter()
                .map(|(x, y)| 2.0 * (a * x + b - y) * x)
                .sum::<f64>()
                / n;
            let cuesta_b = DATOS
                .iter()
                .map(|(x, y)| 2.0 * (a * x + b - y))
                .sum::<f64>()
                / n;
            a -= ritmo * cuesta_a;
            b -= ritmo * cuesta_b;
        }
    }
}
