//! Vectores de dos números y transformaciones.
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}

pub const fn v2(x: f32, y: f32) -> V2 {
    V2 { x, y }
}

impl V2 {
    pub const CERO: Self = v2(0.0, 0.0);

    /// Cuánto apuntan los dos en la misma dirección.
    pub fn escalar(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y
    }

    pub fn largo(self) -> f32 {
        self.escalar(self).sqrt()
    }

    /// La misma dirección con largo 1. El vector cero se queda en cero.
    pub fn unitario(self) -> Self {
        let largo = self.largo();
        if largo > 0.0 {
            self * (1.0 / largo)
        } else {
            Self::CERO
        }
    }

    pub fn girado(self, angulo: f32) -> Self {
        let (s, c) = angulo.sin_cos();
        v2(self.x * c - self.y * s, self.x * s + self.y * c)
    }

    /// El punto que está a una fracción `t` del camino hacia `o`.
    pub fn hacia(self, o: Self, t: f32) -> Self {
        self + (o - self) * t
    }
}

impl Add for V2 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        v2(self.x + o.x, self.y + o.y)
    }
}
impl AddAssign for V2 {
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}
impl Sub for V2 {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        v2(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for V2 {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        v2(self.x * k, self.y * k)
    }
}
impl Neg for V2 {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.0
    }
}

/// Dónde está algo, cuánto está girado y qué tamaño tiene.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transformacion {
    pub posicion: V2,
    pub giro: f32,
    pub escala: f32,
}

impl Transformacion {
    pub const IDENTIDAD: Self = Self {
        posicion: V2::CERO,
        giro: 0.0,
        escala: 1.0,
    };

    /// Lleva un punto del mundo del objeto al mundo de su padre.
    pub fn aplicar(&self, punto: V2) -> V2 {
        (punto * self.escala).girado(self.giro) + self.posicion
    }

    /// La transformación de un hijo, vista desde el mundo.
    pub fn con_hijo(&self, hijo: &Self) -> Self {
        Self {
            posicion: self.aplicar(hijo.posicion),
            giro: self.giro + hijo.giro,
            escala: self.escala * hijo.escala,
        }
    }
}
