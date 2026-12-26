//! Una red de ocho neuronas aprende una curva que ninguna recta puede seguir.
use aprende::cinta::{Cinta, Num};

const OCULTAS: usize = 8;

/// salida = suma de p[i] · tanh(entrada · q[i] + r[i]), más un número suelto
fn red(c: &mut Cinta, pesos: &[Num], x: f64) -> Num {
    let x = c.dato(x);
    let mut total = pesos[3 * OCULTAS];
    for p in pesos[..3 * OCULTAS].chunks(3) {
        let dentro = c.por(x, p[1]);
        let dentro = c.suma(dentro, p[2]);
        let encendida = c.tanh(dentro);
        let aporta = c.por(encendida, p[0]);
        total = c.suma(total, aporta);
    }
    total
}

fn main() {
    let puntos: Vec<(f64, f64)> = (0..40)
        .map(|i| f64::from(i) / 39.0 * 6.0 - 3.0)
        .map(|x| (x, (2.0 * x).sin()))
        .collect();
    // Al empezar, pesos pequeños y distintos. Si fueran iguales, aprenderían lo mismo.
    let mut pesos: Vec<f64> = (0..3 * OCULTAS + 1)
        .map(|i| ((i * 7919 % 101) as f64 / 50.0 - 1.0) * 1.5)
        .collect();
    let mut inercia = vec![0.0; pesos.len()];

    for vuelta in 0..=4000 {
        let mut c = Cinta::default();
        let p: Vec<Num> = pesos.iter().map(|p| c.dato(*p)).collect();
        let mut error = c.dato(0.0);
        for (x, y) in &puntos {
            let (dice, real) = (red(&mut c, &p, *x), c.dato(*y));
            let fallo = c.resta(dice, real);
            let cuadrado = c.por(fallo, fallo);
            error = c.suma(error, cuadrado);
        }
        if vuelta % 1000 == 0 {
            println!(
                "vuelta {vuelta:>4}: error medio {:.5}",
                c.valor(error) / 40.0
            );
        }
        let cuesta = c.gradientes(error);
        for ((peso, v), p) in pesos.iter_mut().zip(&mut inercia).zip(p) {
            *v = 0.9 * *v - 0.002 * cuesta[p] / 4.0;
            *peso += *v;
        }
    }
}
