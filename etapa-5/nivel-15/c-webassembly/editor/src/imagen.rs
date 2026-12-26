use std::fmt;

/// Píxeles en fila, de cuatro bytes: rojo, verde, azul y opacidad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imagen {
    ancho: usize,
    alto: usize,
    bytes: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ErrorTamano {
    esperados: Option<usize>,
    recibidos: usize,
}

impl fmt::Display for ErrorTamano {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.esperados {
            Some(n) => write!(f, "esperaba {n} bytes y han llegado {}", self.recibidos),
            None => write!(f, "la imagen es demasiado grande"),
        }
    }
}

impl std::error::Error for ErrorTamano {}

impl Imagen {
    pub fn nueva(ancho: u32, alto: u32, bytes: Vec<u8>) -> Result<Self, ErrorTamano> {
        let (ancho, alto) = (ancho as usize, alto as usize);
        let esperados = ancho.checked_mul(alto).and_then(|n| n.checked_mul(4));
        if esperados != Some(bytes.len()) || bytes.is_empty() {
            return Err(ErrorTamano {
                esperados,
                recibidos: bytes.len(),
            });
        }
        Ok(Self { ancho, alto, bytes })
    }

    pub fn ancho(&self) -> usize {
        self.ancho
    }

    pub fn alto(&self) -> usize {
        self.alto
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// El píxel de una posición. Fuera de la imagen repite el del borde.
    pub fn pixel(&self, x: isize, y: isize) -> [u8; 4] {
        let x = x.clamp(0, self.ancho as isize - 1) as usize;
        let y = y.clamp(0, self.alto as isize - 1) as usize;
        let i = (y * self.ancho + x) * 4;
        [
            self.bytes[i],
            self.bytes[i + 1],
            self.bytes[i + 2],
            self.bytes[i + 3],
        ]
    }

    /// Otra imagen del mismo tamaño, calculada píxel a píxel.
    pub fn generar(&self, mut f: impl FnMut(isize, isize) -> [u8; 4]) -> Self {
        let mut bytes = Vec::with_capacity(self.bytes.len());
        for y in 0..self.alto as isize {
            for x in 0..self.ancho as isize {
                bytes.extend(f(x, y));
            }
        }
        Self { bytes, ..*self }
    }

    /// Cambia cada píxel sin mirar a sus vecinos.
    pub fn por_pixel(&self, f: impl Fn([u8; 4]) -> [u8; 4]) -> Self {
        let bytes = self
            .bytes
            .as_chunks()
            .0
            .iter()
            .flat_map(|&p| f(p))
            .collect();
        Self { bytes, ..*self }
    }
}
