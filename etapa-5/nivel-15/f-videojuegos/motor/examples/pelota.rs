//! Una pelota que rebota en la terminal. Con un número, muestra solo esos dibujos.
use motor::bucle::PasoFijo;
use motor::vector::{V2, v2};
use std::io::Write;
use std::time::{Duration, Instant};

const ANCHO: usize = 40;
const ALTO: usize = 10;

struct Pelota {
    posicion: V2,
    antes: V2,
    velocidad: V2,
}

impl Pelota {
    fn paso(&mut self, dt: f32) {
        self.antes = self.posicion;
        self.velocidad.y += 40.0 * dt;
        self.posicion += self.velocidad * dt;
        let (ancho, alto) = (ANCHO as f32 - 1.0, ALTO as f32 - 1.0);
        if self.posicion.y > alto {
            self.posicion.y = alto;
            self.velocidad.y = -26.0;
        }
        if self.posicion.x < 0.0 || self.posicion.x > ancho {
            self.posicion.x = self.posicion.x.clamp(0.0, ancho);
            self.velocidad.x = -self.velocidad.x;
        }
    }

    /// Dibuja entre el paso anterior y el actual, según el tiempo que sobre.
    fn dibujar(&self, resto: f32) -> String {
        let p = self.antes.hacia(self.posicion, resto);
        let (px, py) = (p.x.round() as usize, p.y.round() as usize);
        let mut s = String::new();
        for y in 0..ALTO {
            for x in 0..ANCHO {
                s.push(if (x, y) == (px, py) { 'O' } else { ' ' });
            }
            s.push_str("|\n");
        }
        s + &"-".repeat(ANCHO)
    }
}

fn main() -> std::io::Result<()> {
    let mut pelota = Pelota {
        posicion: v2(2.0, 1.0),
        antes: v2(2.0, 1.0),
        velocidad: v2(14.0, 0.0),
    };
    let mut reloj = PasoFijo::new(120);

    if let Some(n) = std::env::args().nth(1).and_then(|n| n.parse::<u32>().ok()) {
        // Sin reloj de verdad: siempre sale lo mismo.
        for _ in 0..n {
            for _ in 0..reloj.pasos(0.25) {
                pelota.paso(reloj.paso as f32);
            }
            println!("{}", pelota.dibujar(reloj.resto()));
        }
        return Ok(());
    }

    let mut salida = std::io::stdout();
    write!(salida, "\x1b[2J")?; // borra la pantalla
    let (inicio, mut antes) = (Instant::now(), Instant::now());
    while inicio.elapsed() < Duration::from_secs(10) {
        let ahora = Instant::now();
        for _ in 0..reloj.pasos((ahora - antes).as_secs_f64()) {
            pelota.paso(reloj.paso as f32);
        }
        antes = ahora;
        writeln!(salida, "\x1b[H{}", pelota.dibujar(reloj.resto()))?;
        salida.flush()?;
        std::thread::sleep(Duration::from_millis(15));
    }
    Ok(())
}
