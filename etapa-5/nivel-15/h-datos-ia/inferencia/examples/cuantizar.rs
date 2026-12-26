//! Cambia cada peso de 32 bits por uno de 8, de 4 o de 2, y mira qué se pierde.
use candle_core::{Device, Result, Tensor, safetensors};
use inferencia::cifras::{PIXELES, muchas};
use inferencia::modelo::elegir;

/// Reparte los valores en escalones iguales. Devuelve enteros y el alto del escalón.
fn cuantizar(pesos: &[f32], bits: u32) -> (Vec<i8>, f32) {
    let tope = ((1 << (bits - 1)) - 1) as f32; // 127 con 8 bits
    let mayor = pesos.iter().fold(0.0f32, |m, p| m.max(p.abs()));
    let escalon = (mayor / tope).max(f32::MIN_POSITIVE);
    (
        pesos.iter().map(|p| (p / escalon).round() as i8).collect(),
        escalon,
    )
}

struct Capa {
    pesos: Vec<f32>,
    base: Vec<f32>,
}

impl Capa {
    fn aplicar(&self, x: &[f32]) -> Vec<f32> {
        let filas = self.pesos.chunks(x.len()).zip(&self.base);
        filas
            .map(|(p, b)| p.iter().zip(x).map(|(p, x)| p * x).sum::<f32>() + b)
            .collect()
    }
    fn aproximada(&self, bits: u32) -> Capa {
        let (enteros, escalon) = cuantizar(&self.pesos, bits);
        let pesos = enteros.iter().map(|e| f32::from(*e) * escalon).collect();
        Capa {
            pesos,
            base: self.base.clone(),
        }
    }
}

fn main() -> Result<()> {
    let t = safetensors::load("modelo/cifras.safetensors", &Device::Cpu)?;
    let sacar = |n: &str| -> Result<Vec<f32>> { Tensor::flatten_all(&t[n])?.to_vec1() };
    let capa = |n: &str| -> Result<Capa> {
        Ok(Capa {
            pesos: sacar(&format!("{n}.weight"))?,
            base: sacar(&format!("{n}.bias"))?,
        })
    };
    let (una, dos) = (capa("primera")?, capa("segunda")?);
    let (cifras, dibujos) = muchas(2, 5_000);
    let cuantos = una.pesos.len() + dos.pesos.len();

    println!("{:<10}{:>12}{:>12}", "bits", "tamaño", "aciertos");
    for bits in [32, 8, 4, 3, 2] {
        let (una, dos) = if bits == 32 {
            (capa("primera")?, capa("segunda")?)
        } else {
            (una.aproximada(bits), dos.aproximada(bits))
        };
        let bien = dibujos.chunks(PIXELES).zip(&cifras).filter(|(d, c)| {
            let mut dentro = una.aplicar(d);
            dentro.iter_mut().for_each(|v| *v = v.max(0.0));
            elegir(&dos.aplicar(&dentro)).cifra == **c as usize
        });
        let bien = bien.count() as f64 / 50.0;
        println!(
            "{bits:<10}{:>10.1}KB{bien:>11.1}%",
            (cuantos * bits as usize) as f64 / 8e3
        );
    }
    Ok(())
}
