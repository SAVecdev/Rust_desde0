//! Regresión lineal: una suma de pesos por entradas, aprendida bajando cuestas.

/// Lleva cada columna a media 0 y anchura 1. Se calcula solo con lo de entrenar.
#[derive(Debug, Clone)]
pub struct Escala {
    media: Vec<f64>,
    ancho: Vec<f64>,
}

impl Escala {
    pub fn de(filas: &[Vec<f64>]) -> Self {
        let columnas = filas.first().map_or(0, Vec::len);
        let n = filas.len().max(1) as f64;
        let resumir = |c: usize| {
            let media = filas.iter().map(|f| f[c]).sum::<f64>() / n;
            let varianza = filas.iter().map(|f| (f[c] - media).powi(2)).sum::<f64>() / n;
            // Una columna que no cambia no se divide entre cero.
            (
                media,
                if varianza > 1e-12 {
                    varianza.sqrt()
                } else {
                    1.0
                },
            )
        };
        let (media, ancho) = (0..columnas).map(resumir).unzip();
        Escala { media, ancho }
    }
    pub fn aplicar(&self, fila: &[f64]) -> Vec<f64> {
        let cambios = self.media.iter().zip(&self.ancho);
        fila.iter()
            .zip(cambios)
            .map(|(x, (m, a))| (x - m) / a)
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct Lineal {
    escala: Escala,
    pesos: Vec<f64>,
    base: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Receta {
    pub vueltas: usize,
    /// Cuánto se avanza en cada vuelta.
    pub ritmo: f64,
    /// Cuánto se castigan los pesos grandes. Cero, nada.
    pub freno: f64,
}

impl Lineal {
    /// `filas` son las entradas y `real` lo que ocurrió en cada una.
    pub fn entrenar(filas: &[Vec<f64>], real: &[f64], receta: Receta) -> Self {
        assert!(!filas.is_empty() && filas.len() == real.len());
        let escala = Escala::de(filas);
        let filas: Vec<_> = filas.iter().map(|f| escala.aplicar(f)).collect();
        let n = real.len() as f64;
        let mut m = Lineal {
            pesos: vec![0.0; filas[0].len()],
            base: 0.0,
            escala,
        };
        for _ in 0..receta.vueltas {
            let mut cuesta = vec![0.0; m.pesos.len()];
            let mut cuesta_base = 0.0;
            for (fila, real) in filas.iter().zip(real) {
                let fallo = m.cuenta(fila) - real;
                cuesta_base += fallo;
                for (c, x) in cuesta.iter_mut().zip(fila) {
                    *c += fallo * x;
                }
            }
            m.base -= receta.ritmo * cuesta_base / n;
            for (p, c) in m.pesos.iter_mut().zip(cuesta) {
                *p -= receta.ritmo * (c / n + receta.freno * *p);
            }
        }
        m
    }

    /// El mismo resultado de un solo golpe, sin vueltas. Existe solo porque el
    /// modelo es lineal: se resuelve un sistema de ecuaciones.
    pub fn directo(filas: &[Vec<f64>], real: &[f64], freno: f64) -> Self {
        assert!(!filas.is_empty() && filas.len() == real.len());
        let escala = Escala::de(filas);
        let n = real.len() as f64;
        let base = real.iter().sum::<f64>() / n;
        let k = filas[0].len();
        // Cada fila del sistema: k incógnitas y el resultado.
        let mut s = vec![vec![0.0; k + 1]; k];
        for (fila, real) in filas.iter().zip(real) {
            let f = escala.aplicar(fila);
            for (i, x) in f.iter().enumerate().filter(|(_, x)| **x != 0.0) {
                for (celda, y) in s[i].iter_mut().zip(&f) {
                    *celda += x * y / n;
                }
                s[i][k] += x * (real - base) / n;
            }
        }
        for (i, fila) in s.iter_mut().enumerate() {
            fila[i] += freno;
        }
        Lineal {
            pesos: resolver(s),
            base,
            escala,
        }
    }

    fn cuenta(&self, fila: &[f64]) -> f64 {
        self.base + self.pesos.iter().zip(fila).map(|(p, x)| p * x).sum::<f64>()
    }

    pub fn predecir(&self, fila: &[f64]) -> f64 {
        self.cuenta(&self.escala.aplicar(fila))
    }
}

/// Eliminación de Gauss: despejar una incógnita en cada paso.
fn resolver(mut s: Vec<Vec<f64>>) -> Vec<f64> {
    let k = s.len();
    for i in 0..k {
        // La fila con el número más grande, para dividir entre él sin perder precisión.
        let mejor = (i..k).max_by(|a, b| s[*a][i].abs().total_cmp(&s[*b][i].abs()));
        s.swap(i, mejor.unwrap_or(i));
        let pivote = s[i].clone();
        if pivote[i].abs() < 1e-12 {
            continue; // esta columna no aporta nada nuevo
        }
        for (_, fila) in s.iter_mut().enumerate().filter(|(j, _)| *j != i) {
            let veces = fila[i] / pivote[i];
            for (celda, p) in fila.iter_mut().zip(&pivote).skip(i) {
                *celda -= veces * p;
            }
        }
    }
    (0..k)
        .map(|i| {
            if s[i][i].abs() < 1e-12 {
                0.0
            } else {
                s[i][k] / s[i][i]
            }
        })
        .collect()
}
