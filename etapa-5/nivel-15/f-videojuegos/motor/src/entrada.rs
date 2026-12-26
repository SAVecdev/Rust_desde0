//! Botones: si está pulsado y si **acaba** de pulsarse son preguntas distintas.
use std::collections::HashSet;
use std::hash::Hash;

#[derive(Debug, Clone)]
pub struct Entrada<B> {
    pulsados: HashSet<B>,
    nuevos: HashSet<B>,
}

impl<B> Default for Entrada<B> {
    fn default() -> Self {
        Self {
            pulsados: HashSet::new(),
            nuevos: HashSet::new(),
        }
    }
}

impl<B: Eq + Hash + Copy> Entrada<B> {
    pub fn pulsar(&mut self, b: B) {
        // El sistema repite la tecla mientras se mantiene: eso no es pulsarla otra vez.
        if self.pulsados.insert(b) {
            self.nuevos.insert(b);
        }
    }

    pub fn soltar(&mut self, b: B) {
        self.pulsados.remove(&b);
    }

    /// Para moverse: ¿está pulsado ahora?
    pub fn esta(&self, b: B) -> bool {
        self.pulsados.contains(&b)
    }

    /// Para saltar: ¿se ha pulsado desde el último paso?
    pub fn acaba(&self, b: B) -> bool {
        self.nuevos.contains(&b)
    }

    /// Se llama al terminar cada **paso** de simulación, no cada imagen.
    pub fn fin_del_paso(&mut self) {
        self.nuevos.clear();
    }
}
