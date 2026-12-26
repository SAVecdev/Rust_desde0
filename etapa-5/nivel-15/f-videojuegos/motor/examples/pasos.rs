//! La misma pelota en ordenadores de distinta velocidad.
use motor::bucle::PasoFijo;

#[derive(Clone)]
struct Pelota {
    altura: f64,
    velocidad: f64,
}

impl Pelota {
    const NUEVA: Self = Self {
        altura: 5.0,
        velocidad: 0.0,
    };

    fn mover(&mut self, dt: f64) {
        self.velocidad -= 9.8 * dt;
        self.altura += self.velocidad * dt;
        if self.altura < 0.0 {
            self.altura = -self.altura;
            self.velocidad = -self.velocidad * 0.8;
        }
    }
}

fn main() {
    println!("altura a los 3 segundos:");
    println!(
        "{:>16}  {:>13}  {:>10}",
        "imágenes/s", "paso variable", "paso fijo"
    );
    for imagenes in [20, 30, 60, 144, 240] {
        let dt = 1.0 / f64::from(imagenes);
        let (mut variable, mut fija) = (Pelota::NUEVA, Pelota::NUEVA);
        let mut reloj = PasoFijo::new(120);
        for _ in 0..imagenes * 3 {
            variable.mover(dt);
            for _ in 0..reloj.pasos(dt + 1e-9) {
                fija.mover(reloj.paso);
            }
        }
        println!(
            "{imagenes:>16}  {:>13.3}  {:>10.3}",
            variable.altura, fija.altura
        );
    }
}
