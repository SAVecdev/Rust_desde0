//! El modelo ya entrenado, listo para usar. No sabe cómo se entrenó.
use crate::cifras::PIXELES;
use std::io::Cursor;
use std::sync::Arc;
use tract_onnx::prelude::*;

/// Va dentro del ejecutable: no se puede desplegar uno sin el otro.
const ONNX: &[u8] = include_bytes!("../modelo/cifras.onnx");

pub struct Modelo {
    plan: Arc<TypedRunnableModel>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Respuesta {
    pub cifra: usize,
    pub confianza: f32,
}

impl Modelo {
    pub fn cargar() -> TractResult<Self> {
        // El archivo dice que la entrada mide N por 144: N se decide en cada lote.
        let modelo = tract_onnx::onnx().model_for_read(&mut Cursor::new(ONNX))?;
        Ok(Modelo {
            plan: modelo.into_optimized()?.into_runnable()?,
        })
    }

    /// Clasifica varias imágenes de una vez.
    pub fn clasificar(&self, dibujos: &[f32]) -> TractResult<Vec<Respuesta>> {
        let entrada = Tensor::from_shape(&[dibujos.len() / PIXELES, PIXELES], dibujos)?;
        let salida = self.plan.run(tvec!(entrada.into()))?;
        let notas = salida[0].to_plain_array_view::<f32>()?;
        Ok(notas
            .rows()
            .into_iter()
            .map(|fila| elegir(&fila.to_vec()))
            .collect())
    }
}

/// De notas sueltas a una elección con su confianza, que suman 1 entre todas.
pub fn elegir(notas: &[f32]) -> Respuesta {
    let maxima = notas.iter().copied().fold(f32::MIN, f32::max);
    // Restar la mayor evita que `exp` se salga de rango.
    let suma: f32 = notas.iter().map(|n| (n - maxima).exp()).sum();
    let cifra = notas.iter().position(|n| *n == maxima).unwrap_or(0);
    Respuesta {
        cifra,
        confianza: 1.0 / suma,
    }
}
