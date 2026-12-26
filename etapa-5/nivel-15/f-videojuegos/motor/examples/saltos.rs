//! Un recorrido por el mapa, dibujado con la estela del personaje.
use motor::plataformas::{Mando, Mapa, Personaje, TAMANO};
use motor::vector::v2;

const DIBUJO: &str = "\
..............................
..............................
..............................
...............##.............
..............................
..............................
....................###.......
####.............#######......
##########...#################";

fn main() {
    let mapa = Mapa::leer(DIBUJO);
    let mut p = Personaje::en(v2(1.0, 5.0));
    let mut lienzo: Vec<Vec<u8>> = DIBUJO.lines().map(|l| l.as_bytes().to_vec()).collect();
    // Los pasos en los que se pulsa salto.
    let saltos = [56, 108];
    for paso in 0..190 {
        let mando = Mando {
            rumbo: 1.0,
            salta: saltos.contains(&paso),
            mantiene: saltos.iter().any(|s| (*s..s + 20).contains(&paso)),
        };
        p.paso(&mapa, mando);
        let centro = p.posicion + TAMANO * 0.5;
        lienzo[centro.y as usize][centro.x as usize] = if p.en_suelo { b'_' } else { b'o' };
    }
    for fila in lienzo {
        println!("{}", String::from_utf8_lossy(&fila));
    }
}
