use crate::imagen::Imagen;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filtro {
    Gris,
    Invertir,
    Aclarar,
    Desenfocar,
    Bordes,
}

impl FromStr for Filtro {
    type Err = std::io::Error;

    fn from_str(nombre: &str) -> Result<Self, Self::Err> {
        Ok(match nombre {
            "gris" => Self::Gris,
            "invertir" => Self::Invertir,
            "aclarar" => Self::Aclarar,
            "desenfocar" => Self::Desenfocar,
            "bordes" => Self::Bordes,
            _ => {
                return Err(std::io::Error::other(format!(
                    "no conozco el filtro «{nombre}»"
                )));
            }
        })
    }
}

impl Filtro {
    /// Aplica el filtro con una fuerza de 0, que no cambia nada, a 100.
    pub fn aplicar(self, imagen: &Imagen, fuerza: u8) -> Imagen {
        let f = u32::from(fuerza);
        match self {
            Self::Gris => imagen.por_pixel(|p| mezclar(p, [luz(p); 3], f)),
            Self::Invertir => {
                imagen.por_pixel(|p| mezclar(p, [255 - p[0], 255 - p[1], 255 - p[2]], f))
            }
            Self::Aclarar => imagen.por_pixel(|p| mezclar(p, [255; 3], f)),
            Self::Desenfocar => desenfocar(imagen, usize::from(fuerza) / 5),
            Self::Bordes => {
                let bordes = bordes(imagen);
                imagen.generar(|x, y| {
                    let [r, g, b, _] = bordes.pixel(x, y);
                    mezclar(imagen.pixel(x, y), [r, g, b], f)
                })
            }
        }
    }
}

/// Entre el color viejo y el nuevo, según la fuerza. La opacidad no cambia.
fn mezclar([r, g, b, a]: [u8; 4], nuevo: [u8; 3], fuerza: u32) -> [u8; 4] {
    let m =
        |x: u8, y: u8| ((u32::from(x) * (100 - fuerza) + u32::from(y) * fuerza + 50) / 100) as u8;
    [m(r, nuevo[0]), m(g, nuevo[1]), m(b, nuevo[2]), a]
}

/// Cuánta luz ve el ojo: el verde pesa mucho y el azul, poco.
fn luz([r, g, b, _]: [u8; 4]) -> u8 {
    ((u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114 + 500) / 1000) as u8
}

/// La media de un cuadrado de vecinos, hecha en dos pasadas: filas y columnas.
fn desenfocar(imagen: &Imagen, radio: usize) -> Imagen {
    if radio == 0 {
        return imagen.clone();
    }
    pasada(&pasada(imagen, radio, (1, 0)), radio, (0, 1))
}

fn pasada(imagen: &Imagen, radio: usize, (dx, dy): (isize, isize)) -> Imagen {
    let r = radio as isize;
    let cuantos = 2 * radio as u32 + 1;
    let mut suma = [0_u32; 4];
    let mover = |suma: &mut [u32; 4], entra: [u8; 4], sale: [u8; 4]| {
        for c in 0..4 {
            suma[c] = suma[c] + u32::from(entra[c]) - u32::from(sale[c]);
        }
    };
    let (largo, lineas) = if dx == 1 {
        (imagen.ancho(), imagen.alto())
    } else {
        (imagen.alto(), imagen.ancho())
    };
    let mut bytes = vec![0; imagen.bytes().len()];
    for linea in 0..lineas as isize {
        // Punto `i` de esta fila o columna.
        let punto = |i: isize| (i * dx + linea * dy, i * dy + linea * dx);
        let ver = |i: isize| imagen.pixel(punto(i).0, punto(i).1);
        suma.fill(0);
        for i in -r..=r {
            mover(&mut suma, ver(i), [0; 4]);
        }
        for i in 0..largo as isize {
            let (x, y) = punto(i);
            let destino = (y as usize * imagen.ancho() + x as usize) * 4;
            for c in 0..4 {
                bytes[destino + c] = ((suma[c] + cuantos / 2) / cuantos) as u8;
            }
            mover(&mut suma, ver(i + r + 1), ver(i - r)); // la ventana avanza un paso
        }
    }
    let mut trozos = bytes.as_chunks().0.iter();
    imagen.generar(|_, _| trozos.next().copied().unwrap_or_default())
}

/// Filtro de Sobel: blanco donde la luz cambia de golpe.
fn bordes(imagen: &Imagen) -> Imagen {
    imagen.generar(|x, y| {
        let l = |dx, dy| i32::from(luz(imagen.pixel(x + dx, y + dy)));
        let horizontal = l(1, -1) + 2 * l(1, 0) + l(1, 1) - l(-1, -1) - 2 * l(-1, 0) - l(-1, 1);
        let vertical = l(-1, 1) + 2 * l(0, 1) + l(1, 1) - l(-1, -1) - 2 * l(0, -1) - l(1, -1);
        let fuerza = (horizontal.abs() + vertical.abs()).min(255) as u8;
        [fuerza, fuerza, fuerza, 255]
    })
}
