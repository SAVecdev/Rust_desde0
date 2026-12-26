//! El modelo, la referencia tonta con la que se compara, y su ficha.
use crate::datos::Hora;
use aprende::error_medio;
use aprende::lineal::Lineal;
use explora::ESTACIONES;
use serde::Serialize;
use std::ops::RangeInclusive;

const E: usize = ESTACIONES.len();

/// La media de siempre: esta estación, a esta hora, en este tipo de día.
pub struct Costumbre(Vec<f64>);

fn casilla(h: &Hora) -> usize {
    let finde = usize::from(h.dia % 7 >= 5);
    (h.estacion * 2 + finde) * 24 + h.hora as usize
}

impl Costumbre {
    pub fn de(horas: &[Hora]) -> Self {
        let mut suma = vec![(0.0, 0.0); E * 48];
        for h in horas {
            let s = &mut suma[casilla(h)];
            *s = (s.0 + h.viajes, s.1 + 1.0);
        }
        Costumbre(
            suma.into_iter()
                .map(|(s, n)| s / f64::max(n, 1.0))
                .collect(),
        )
    }
    pub fn predecir(&self, h: &Hora) -> f64 {
        self.0[casilla(h)]
    }
}

/// Lo que ve el modelo. Solo cosas que se saben antes de la hora en cuestión.
fn rasgos(h: &Hora) -> Vec<f64> {
    let mut r = vec![0.0; E + 48 + 3];
    r[h.estacion] = 1.0;
    r[E + casilla(h) % 48] = 1.0;
    r[E + 48] = h.grados;
    r[E + 49] = h.grados * h.grados;
    r[E + 50] = (1.0 + 1.5 * h.lluvia).ln();
    r
}

pub struct Modelo {
    lineal: Lineal,
    costumbre: Costumbre,
    /// El modelo aprende logaritmos, y al deshacerlos se queda algo corto.
    ajuste: f64,
    grados: RangeInclusive<f64>,
    lluvia: RangeInclusive<f64>,
    pub ficha: Ficha,
}

/// Lo que cualquiera debería poder preguntar sobre un modelo.
#[derive(Debug, Clone, Serialize)]
pub struct Ficha {
    pub ejemplos: usize,
    pub entrenado_hasta_el_dia: u32,
    /// Viajes por hora de diferencia, en días posteriores que no vio.
    pub error_modelo: f64,
    pub error_costumbre: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Prediccion {
    pub viajes: f64,
    pub lo_habitual: f64,
    /// Se le pide algo que no se parece a nada de lo que aprendió.
    pub fuera_de_lo_visto: bool,
}

fn rango(valores: impl Iterator<Item = f64>) -> RangeInclusive<f64> {
    let (menor, mayor) = valores.fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
    menor..=mayor
}

impl Modelo {
    /// Aprende con los primeros días y se examina con los últimos.
    pub fn entrenar(horas: &[Hora]) -> Self {
        let ultimo = horas.iter().map(|h| h.dia).max().unwrap_or(0);
        let corte = ultimo * 4 / 5;
        let (pasado, futuro): (Vec<Hora>, Vec<Hora>) = horas.iter().partition(|h| h.dia < corte);

        let filas: Vec<_> = pasado.iter().map(rasgos).collect();
        let logaritmos: Vec<_> = pasado.iter().map(|h| (1.0 + h.viajes).ln()).collect();
        let mut m = Modelo {
            lineal: Lineal::directo(&filas, &logaritmos, 1e-4),
            costumbre: Costumbre::de(&pasado),
            ajuste: 1.0,
            grados: rango(pasado.iter().map(|h| h.grados)),
            lluvia: rango(pasado.iter().map(|h| h.lluvia)),
            ficha: Ficha {
                ejemplos: pasado.len(),
                entrenado_hasta_el_dia: corte,
                error_modelo: 0.0,
                error_costumbre: 0.0,
            },
        };
        let total: f64 = pasado.iter().map(|h| h.viajes).sum();
        m.ajuste = total / pasado.iter().map(|h| m.viajes(h)).sum::<f64>();

        let real: Vec<_> = futuro.iter().map(|h| h.viajes).collect();
        let del_modelo: Vec<_> = futuro.iter().map(|h| m.viajes(h)).collect();
        let de_siempre: Vec<_> = futuro.iter().map(|h| m.costumbre.predecir(h)).collect();
        m.ficha.error_modelo = error_medio(&del_modelo, &real);
        m.ficha.error_costumbre = error_medio(&de_siempre, &real);
        m
    }

    fn viajes(&self, h: &Hora) -> f64 {
        ((self.lineal.predecir(&rasgos(h)).exp() - 1.0) * self.ajuste).max(0.0)
    }

    pub fn predecir(&self, h: &Hora) -> Prediccion {
        Prediccion {
            viajes: self.viajes(h),
            lo_habitual: self.costumbre.predecir(h),
            fuera_de_lo_visto: !self.grados.contains(&h.grados) || !self.lluvia.contains(&h.lluvia),
        }
    }
}
