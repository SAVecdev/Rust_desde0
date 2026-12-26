//! Entrena la red con Candle y guarda los pesos en `modelo/cifras.safetensors`.
use candle_core::{DType, Device, Result, Tensor, Var};
use candle_nn::{AdamW, Linear, Module, Optimizer, VarBuilder, VarMap, linear, loss, ops};
use inferencia::cifras::{Azar, PIXELES, muchas};

struct Red {
    primera: Linear,
    segunda: Linear,
}

impl Red {
    fn nueva(vb: VarBuilder) -> Result<Self> {
        let primera = linear(PIXELES, 48, vb.pp("primera"))?;
        Ok(Red {
            primera,
            segunda: linear(48, 10, vb.pp("segunda"))?,
        })
    }
}

impl Module for Red {
    fn forward(&self, x: &Tensor) -> Result<Tensor> {
        self.segunda.forward(&self.primera.forward(x)?.relu()?)
    }
}

fn aciertos(red: &Red, x: &Tensor, y: &Tensor) -> Result<f32> {
    let dice = red.forward(x)?.argmax(1)?.to_dtype(DType::U32)?;
    dice.eq(y)?.to_dtype(DType::F32)?.mean_all()?.to_scalar()
}

/// Pesos iniciales que se repiten: con la misma semilla, el mismo modelo.
fn repetible(pesos: &[Var]) -> Result<()> {
    let mut azar = Azar(77);
    let mut pesos: Vec<_> = pesos.iter().collect();
    pesos.sort_by_key(|v| v.elem_count());
    for v in pesos {
        let valores = (0..v.elem_count())
            .map(|_| (azar.uno() - 0.5) * 0.2)
            .collect();
        v.set(&Tensor::from_vec::<_, f32>(valores, v.shape(), v.device())?)?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let aparato = Device::Cpu;
    let tensores = |semilla, n| -> Result<(Tensor, Tensor)> {
        let (cifras, dibujos) = muchas(semilla, n);
        Ok((
            Tensor::from_vec(dibujos, (n, PIXELES), &aparato)?,
            Tensor::from_vec(cifras, n, &aparato)?,
        ))
    };
    let (x, y) = tensores(1, 20_000)?;
    let (x_nuevas, y_nuevas) = tensores(2, 5_000)?; // nunca se usan para aprender

    let pesos = VarMap::new();
    let red = Red::nueva(VarBuilder::from_varmap(&pesos, DType::F32, &aparato))?;
    repetible(&pesos.all_vars())?;
    let mut guia = AdamW::new_lr(pesos.all_vars(), 0.003)?;
    for epoca in 1..=12 {
        let mut total = 0.0;
        for i in 0..200 {
            let (x, y) = (x.narrow(0, i * 100, 100)?, y.narrow(0, i * 100, 100)?);
            let notas = ops::log_softmax(&red.forward(&x)?, 1)?;
            let error = loss::nll(&notas, &y)?;
            guia.backward_step(&error)?;
            total += error.to_scalar::<f32>()?;
        }
        if epoca % 3 == 0 || epoca == 1 {
            println!(
                "época {epoca:>2}: error {:.3}   aciertos {:.1} % vistas, {:.1} % nuevas",
                total / 200.0,
                aciertos(&red, &x, &y)? * 100.0,
                aciertos(&red, &x_nuevas, &y_nuevas)? * 100.0
            );
        }
    }
    pesos.save("modelo/cifras.safetensors")
}
