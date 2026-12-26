//! El bucle de juego con paso fijo.

/// Reparte el tiempo real en pasos iguales.
#[derive(Debug, Clone)]
pub struct PasoFijo {
    /// Cuánto dura un paso, en segundos.
    pub paso: f64,
    /// El tiempo que ha pasado y todavía no se ha simulado.
    guardado: f64,
    /// Lo más que se acepta de una vez.
    tope: f64,
}

impl PasoFijo {
    pub fn new(pasos_por_segundo: u32) -> Self {
        Self {
            paso: 1.0 / f64::from(pasos_por_segundo),
            guardado: 0.0,
            tope: 0.25,
        }
    }

    /// Apunta el tiempo transcurrido y dice cuántos pasos tocan ahora.
    pub fn pasos(&mut self, transcurrido: f64) -> u32 {
        // Si el ordenador se durmió un minuto, no intentamos recuperarlo.
        self.guardado += transcurrido.clamp(0.0, self.tope);
        let mut n = 0;
        while self.guardado >= self.paso {
            self.guardado -= self.paso;
            n += 1;
        }
        n
    }

    /// Entre 0 y 1: qué parte del siguiente paso ya ha pasado.
    pub fn resto(&self) -> f32 {
        (self.guardado / self.paso) as f32
    }
}
