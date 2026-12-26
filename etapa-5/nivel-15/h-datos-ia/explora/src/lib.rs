//! Un servicio de bicis inventado: dos años de viajes, hora a hora.
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

pub const DIAS: u32 = 730;
pub const ESTACIONES: [(&str, f64); 6] = [
    ("Plaza Mayor", 9.0),
    ("Universidad", 8.0),
    ("Estación", 7.0),
    ("Playa", 5.0),
    ("Hospital", 4.0),
    ("Mirador", 2.0),
];

/// Azar que se repite: todo el mundo que siga el libro tiene los mismos datos.
pub struct Azar(u64);

impl Azar {
    pub fn nuevo(semilla: u64) -> Self {
        Azar(semilla.max(1))
    }
    /// Entre 0 y 1.
    pub fn uno(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Campana de Gauss de centro 0 y anchura 1.
    pub fn normal(&mut self) -> f64 {
        let (r, giro) = ((-2.0 * (1.0 - self.uno()).ln()).sqrt(), self.uno());
        r * (giro * std::f64::consts::TAU).cos()
    }
}

/// El tiempo que hace en una hora.
#[derive(Debug, Clone, Copy)]
pub struct Clima {
    pub grados: f64,
    pub lluvia: f64,
}

/// Cuántos viajes se esperan. Es la verdad que luego intentará descubrir el modelo.
pub fn esperados(peso: f64, dia: u32, hora: u32, c: Clima) -> f64 {
    let hora = f64::from(hora);
    let pico = |centro: f64, ancho: f64| (-((hora - centro) / ancho).powi(2)).exp();
    let perfil = if dia % 7 >= 5 {
        0.15 + 1.3 * pico(16.0, 5.0) // fin de semana: una tarde larga
    } else {
        0.1 + 1.6 * pico(8.0, 1.6) + 1.7 * pico(18.0, 2.4) + 0.5 * pico(14.0, 2.0)
    };
    let calor = (1.0 - ((c.grados - 22.0) / 24.0).powi(2)).max(0.1);
    let mojado = 1.0 / (1.0 + 1.5 * c.lluvia);
    peso * 2.4 * perfil * calor * mojado
}

/// Escribe `viajes.csv` y devuelve cuántos viajes hay.
pub fn crear_csv(ruta: &Path) -> io::Result<u64> {
    let mut f = BufWriter::new(File::create(ruta)?);
    writeln!(f, "dia,hora,estacion,minutos,socio,grados,lluvia")?;
    let mut azar = Azar::nuevo(2024);
    let mut total = 0;
    let mut nublado = 0.0f64;
    for dia in 0..DIAS {
        let anual = (f64::from(dia) / 365.0 * std::f64::consts::TAU).cos();
        let del_dia = 15.0 - 9.0 * anual + 3.0 * azar.normal();
        nublado = 0.6 * nublado + azar.normal() * 0.7;
        for hora in 0..24 {
            let diario = ((f64::from(hora) - 15.0) / 24.0 * std::f64::consts::TAU).cos();
            let grados = ((del_dia + 4.0 * diario) * 10.0).round() / 10.0;
            let llueve = nublado > 0.7 && azar.uno() < 0.5;
            let lluvia = if llueve {
                (azar.uno() * 40.0).round() / 10.0
            } else {
                0.0
            };
            for (nombre, peso) in ESTACIONES {
                let media = esperados(peso, dia, hora, Clima { grados, lluvia });
                let viajes = (media + media.sqrt() * azar.normal()).round().max(0.0) as u32;
                for _ in 0..viajes {
                    let socio = azar.uno() < 0.7;
                    let minutos = (azar.normal() * 0.5 + if socio { 2.4 } else { 3.1 }).exp();
                    write!(f, "{dia},{hora},{nombre},")?;
                    match azar.uno() {
                        x if x < 0.02 => {}                     // el sensor no anotó nada
                        x if x < 0.022 => write!(f, "1440.0")?, // la bici no se devolvió bien
                        _ => write!(f, "{minutos:.1}")?,
                    }
                    writeln!(f, ",{socio},{grados:.1},{lluvia:.1}")?;
                    total += 1;
                }
            }
        }
    }
    f.flush()?;
    Ok(total)
}
