//! Gradientes automáticos: se apunta cada cuenta y luego se recorre al revés.

/// Una posición en la cinta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Num(usize);

struct Paso {
    valor: f64,
    /// De quién sale, y cuánto cambia este si cambia aquel.
    padres: [(usize, f64); 2],
}

#[derive(Default)]
pub struct Cinta(Vec<Paso>);

impl Cinta {
    fn apuntar(&mut self, valor: f64, padres: [(usize, f64); 2]) -> Num {
        self.0.push(Paso { valor, padres });
        Num(self.0.len() - 1)
    }

    /// Un número que entra: un dato o un peso. No sale de nadie.
    pub fn dato(&mut self, valor: f64) -> Num {
        self.apuntar(valor, [(0, 0.0); 2])
    }
    pub fn valor(&self, n: Num) -> f64 {
        self.0[n.0].valor
    }

    pub fn suma(&mut self, a: Num, b: Num) -> Num {
        self.apuntar(self.valor(a) + self.valor(b), [(a.0, 1.0), (b.0, 1.0)])
    }
    pub fn resta(&mut self, a: Num, b: Num) -> Num {
        self.apuntar(self.valor(a) - self.valor(b), [(a.0, 1.0), (b.0, -1.0)])
    }
    pub fn por(&mut self, a: Num, b: Num) -> Num {
        let (x, y) = (self.valor(a), self.valor(b));
        self.apuntar(x * y, [(a.0, y), (b.0, x)])
    }
    /// Una curva en forma de S, entre -1 y 1.
    pub fn tanh(&mut self, a: Num) -> Num {
        let t = self.valor(a).tanh();
        self.apuntar(t, [(a.0, 1.0 - t * t), (0, 0.0)])
    }

    /// Cuánto cambia `final_` si se mueve un poco cada uno de los demás.
    pub fn gradientes(&self, final_: Num) -> Vec<f64> {
        let mut g = vec![0.0; self.0.len()];
        g[final_.0] = 1.0;
        for i in (0..=final_.0).rev() {
            for (padre, cuanto) in self.0[i].padres {
                g[padre] += g[i] * cuanto;
            }
        }
        g
    }
}

impl std::ops::Index<Num> for Vec<f64> {
    type Output = f64;
    fn index(&self, n: Num) -> &f64 {
        &self[n.0]
    }
}
