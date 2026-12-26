//! Doce puntos con ruido y polinomios cada vez más listos.
use aprende::error_medio;
use aprende::lineal::Lineal;

/// La verdad, que en la vida real nadie te dice.
fn verdad(x: f64) -> f64 {
    10.0 + 6.0 * (x * 1.2).sin()
}

fn main() {
    let ruido = [
        1.6, -2.1, 0.9, 1.8, -1.2, -1.9, 2.2, 0.4, -1.5, 2.0, -0.8, 1.1,
    ];
    let puntos: Vec<(f64, f64)> = ruido
        .iter()
        .enumerate()
        .map(|(i, r)| (i as f64 * 0.5, r))
        .map(|(x, r)| (x, verdad(x) + r))
        .collect();
    // Los que el modelo no ve: en medio de los otros, con otro ruido.
    let nuevos: Vec<(f64, f64)> = (0..11)
        .map(|i| i as f64 * 0.5 + 0.25)
        .zip(ruido.iter().rev())
        .map(|(x, r)| (x, verdad(x) + r))
        .collect();

    println!(
        "{:<8}{:>14}{:>14}{:>18}",
        "grado", "error visto", "error nuevo", "con freno, nuevo"
    );
    for grado in [1, 2, 3, 4, 6, 9, 11] {
        // Curvas de Chebyshev: los mismos polinomios, escritos de forma más estable.
        let fila = |x: f64| {
            let angulo = (x / 2.75 - 1.0).clamp(-1.0, 1.0).acos();
            (1..=grado)
                .map(|g| (f64::from(g) * angulo).cos())
                .collect::<Vec<_>>()
        };
        let (filas, real): (Vec<_>, Vec<_>) = puntos.iter().map(|(x, y)| (fila(*x), *y)).unzip();
        let medir = |m: &Lineal, donde: &[(f64, f64)]| {
            let (dice, real): (Vec<_>, Vec<_>) = donde
                .iter()
                .map(|(x, y)| (m.predecir(&fila(*x)), *y))
                .unzip();
            error_medio(&dice, &real)
        };
        let libre = Lineal::directo(&filas, &real, 0.0);
        let frenado = Lineal::directo(&filas, &real, 0.05);
        println!(
            "{grado:<8}{:>14.2}{:>14.2}{:>18.2}",
            medir(&libre, &puntos),
            medir(&libre, &nuevos),
            medir(&frenado, &nuevos)
        );
    }
}
