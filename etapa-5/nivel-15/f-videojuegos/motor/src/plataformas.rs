//! Un personaje que corre y salta por un mapa de cuadros.
use crate::vector::{V2, v2};

/// El mundo se mide en cuadros. Y crece hacia **abajo**, como en el mapa escrito.
pub struct Mapa {
    ancho: i32,
    solidos: Vec<bool>,
}

impl Mapa {
    /// `#` es pared. Lo demás, aire.
    pub fn leer(dibujo: &str) -> Self {
        let filas: Vec<&str> = dibujo.lines().collect();
        let ancho = filas.iter().map(|f| f.len()).max().unwrap_or(0);
        let casilla = |f: &&str, x| f.as_bytes().get(x) == Some(&b'#');
        Self {
            ancho: ancho as i32,
            solidos: (filas.iter())
                .flat_map(|f| (0..ancho).map(move |x| casilla(f, x)))
                .collect(),
        }
    }

    pub fn alto(&self) -> i32 {
        (self.solidos.len() as i32) / self.ancho.max(1)
    }

    /// Fuera del mapa todo es pared: nadie puede escaparse.
    pub fn solido(&self, x: i32, y: i32) -> bool {
        let dentro = (0..self.ancho).contains(&x) && (0..self.alto()).contains(&y);
        !dentro || self.solidos[(y * self.ancho + x) as usize]
    }

    /// ¿Toca alguna pared un rectángulo con esta esquina y este tamaño?
    pub fn choca(&self, esquina: V2, tamano: V2) -> bool {
        let fin = esquina + tamano;
        // Tocar justo el borde no es chocar: por eso se redondea distinto el final.
        let (x0, y0) = (esquina.x.floor() as i32, esquina.y.floor() as i32);
        let (x1, y1) = (fin.x.ceil() as i32, fin.y.ceil() as i32);
        (y0..y1).any(|y| (x0..x1).any(|x| self.solido(x, y)))
    }
}

/// Lo que quiere hacer quien juega en este paso.
#[derive(Debug, Clone, Copy, Default)]
pub struct Mando {
    /// -1 izquierda, 1 derecha.
    pub rumbo: f32,
    /// Acaba de pulsar salto.
    pub salta: bool,
    /// Sigue pulsándolo.
    pub mantiene: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Personaje {
    /// La esquina de arriba a la izquierda.
    pub posicion: V2,
    pub velocidad: V2,
    pub en_suelo: bool,
    /// Pasos que quedan para poder saltar tras dejar el suelo.
    cortesia: u8,
    /// Pasos que se recuerda un salto pedido demasiado pronto.
    recuerdo: u8,
}

pub const TAMANO: V2 = v2(0.7, 0.9);
/// Todo está medido en cuadros y segundos, a 60 pasos por segundo.
pub const PASO: f32 = 1.0 / 60.0;
const GRAVEDAD: f32 = 60.0;
const SALTO: f32 = 18.0;
const CORRER: f32 = 8.0;
const FRENADA: f32 = 0.25;
const CAIDA_MAXIMA: f32 = 25.0;
const PASOS_DE_CORTESIA: u8 = 6;

impl Personaje {
    pub fn en(posicion: V2) -> Self {
        Self {
            posicion,
            velocidad: V2::CERO,
            en_suelo: false,
            cortesia: 0,
            recuerdo: 0,
        }
    }

    /// Un paso de simulación.
    pub fn paso(&mut self, mapa: &Mapa, mando: Mando) {
        let quiere = mando.rumbo.clamp(-1.0, 1.0) * CORRER;
        self.velocidad.x += (quiere - self.velocidad.x) * FRENADA;
        self.velocidad.y = (self.velocidad.y + GRAVEDAD * PASO).min(CAIDA_MAXIMA);

        self.cortesia = if self.en_suelo {
            PASOS_DE_CORTESIA
        } else {
            self.cortesia.saturating_sub(1)
        };
        self.recuerdo = if mando.salta {
            PASOS_DE_CORTESIA
        } else {
            self.recuerdo.saturating_sub(1)
        };
        if self.recuerdo > 0 && self.cortesia > 0 {
            self.velocidad.y = -SALTO;
            (self.recuerdo, self.cortesia) = (0, 0);
        }
        // Soltar el botón a mitad de subida acorta el salto.
        if !mando.mantiene && self.velocidad.y < -SALTO * 0.4 {
            self.velocidad.y = -SALTO * 0.4;
        }

        // Primero un eje y luego el otro: así se sabe contra qué se ha chocado.
        if self.mover(mapa, v2(self.velocidad.x * PASO, 0.0)) {
            self.velocidad.x = 0.0;
        }
        let bajaba = self.velocidad.y > 0.0;
        let choque = self.mover(mapa, v2(0.0, self.velocidad.y * PASO));
        self.en_suelo = choque && bajaba;
        if choque {
            self.velocidad.y = 0.0;
        }
    }

    /// Avanza en un solo eje hasta donde pueda. Dice si ha chocado.
    fn mover(&mut self, mapa: &Mapa, avance: V2) -> bool {
        let destino = self.posicion + avance;
        if !mapa.choca(destino, TAMANO) {
            self.posicion = destino;
            return false;
        }
        // Como mucho avanza medio cuadro, así que la pared está pegada al borde
        // del cuadro al que se quería entrar.
        if avance.x > 0.0 {
            self.posicion.x = (destino.x + TAMANO.x).floor() - TAMANO.x - MARGEN;
        } else if avance.x < 0.0 {
            self.posicion.x = destino.x.floor() + 1.0;
        } else if avance.y > 0.0 {
            self.posicion.y = (destino.y + TAMANO.y).floor() - TAMANO.y - MARGEN;
        } else if avance.y < 0.0 {
            self.posicion.y = destino.y.floor() + 1.0;
        }
        true
    }
}

/// Un pelo de aire. Con estos tamaños no hace falta, pero con otros un redondeo
/// podría dejarnos dentro de la pared.
const MARGEN: f32 = 0.001;
