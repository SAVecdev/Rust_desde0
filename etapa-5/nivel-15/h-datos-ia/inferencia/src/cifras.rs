//! Fabrica cifras de ejemplo: movidas, sucias y con trazo desigual.
pub const LADO: usize = 12;
pub const PIXELES: usize = LADO * LADO;

/// Cada cifra en 7 filas de 5 puntos.
const MOLDES: [[u8; 7]; 10] = [
    [
        0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
    ],
    [
        0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
    ],
    [
        0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111,
    ],
    [
        0b01110, 0b10001, 0b00001, 0b00110, 0b00001, 0b10001, 0b01110,
    ],
    [
        0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
    ],
    [
        0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
    ],
    [
        0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
    ],
    [
        0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
    ],
    [
        0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
    ],
    [
        0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
    ],
];

pub struct Azar(pub u64);

impl Azar {
    /// Entre 0 y 1.
    pub fn uno(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn hasta(&mut self, n: usize) -> usize {
        (self.uno() * n as f32) as usize
    }
}

/// Una cifra al azar y su dibujo, con valores entre 0 y 1.
pub fn una(azar: &mut Azar) -> (usize, Vec<f32>) {
    let cifra = azar.hasta(10);
    let (arriba, izquierda) = (azar.hasta(LADO - 7), azar.hasta(LADO - 5));
    let torcida = azar.uno() * 0.5 - 0.25;
    let mut dibujo = vec![0.0; PIXELES];
    for (f, fila) in MOLDES[cifra].iter().enumerate() {
        let mueve = ((f as f32 - 3.0) * torcida).round() as isize;
        for c in (0..5).filter(|c| fila >> (4 - c) & 1 == 1) {
            let x = (izquierda + c).saturating_add_signed(mueve).min(LADO - 1);
            dibujo[(arriba + f) * LADO + x] = 0.5 + azar.uno() * 0.5;
        }
    }
    for p in &mut dibujo {
        // Suciedad por todas partes, y algún punto que falta o que sobra.
        let sucio = *p + (azar.uno() - 0.5) * 0.5;
        *p = if azar.uno() < 0.04 {
            azar.uno()
        } else {
            sucio.clamp(0.0, 1.0)
        };
    }
    (cifra, dibujo)
}

pub fn muchas(semilla: u64, cuantas: usize) -> (Vec<u32>, Vec<f32>) {
    let mut azar = Azar(semilla);
    let mut cifras = Vec::with_capacity(cuantas);
    let mut dibujos = Vec::with_capacity(cuantas * PIXELES);
    for _ in 0..cuantas {
        let (cifra, dibujo) = una(&mut azar);
        cifras.push(cifra as u32);
        dibujos.extend(dibujo);
    }
    (cifras, dibujos)
}

/// Para mirarla en la terminal.
pub fn pintar(dibujo: &[f32]) -> String {
    let tono = |p: &f32| [' ', '░', '▒', '▓', '█'][(p * 4.99) as usize % 5];
    dibujo
        .chunks(LADO)
        .map(|f| f.iter().map(tono).collect::<String>() + "\n")
        .collect()
}
