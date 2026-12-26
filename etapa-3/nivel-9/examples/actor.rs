use std::collections::HashMap;
use tokio::sync::{mpsc, oneshot};

enum Orden {
    Ingresar {
        cuenta: String,
        centimos: u64,
    },
    Retirar {
        cuenta: String,
        centimos: u64,
        respuesta: oneshot::Sender<Result<u64, u64>>,
    },
}

#[derive(Clone)]
struct Banco {
    ordenes: mpsc::Sender<Orden>,
}

impl Banco {
    fn abrir() -> Self {
        let (ordenes, rx) = mpsc::channel(32);
        tokio::spawn(llevar_cuentas(rx));
        Self { ordenes }
    }

    async fn ingresar(&self, cuenta: &str, centimos: u64) {
        let orden = Orden::Ingresar {
            cuenta: cuenta.into(),
            centimos,
        };
        self.ordenes
            .send(orden)
            .await
            .expect("el banco está abierto");
    }

    /// Devuelve el saldo que queda o, si no llega, el que hay.
    async fn retirar(&self, cuenta: &str, centimos: u64) -> Result<u64, u64> {
        let (respuesta, rx) = oneshot::channel();
        let orden = Orden::Retirar {
            cuenta: cuenta.into(),
            centimos,
            respuesta,
        };
        self.ordenes
            .send(orden)
            .await
            .expect("el banco está abierto");
        rx.await.expect("el banco siempre contesta")
    }
}

async fn llevar_cuentas(mut ordenes: mpsc::Receiver<Orden>) {
    let mut saldos: HashMap<String, u64> = HashMap::new();
    while let Some(orden) = ordenes.recv().await {
        match orden {
            Orden::Ingresar { cuenta, centimos } => *saldos.entry(cuenta).or_default() += centimos,
            Orden::Retirar {
                cuenta,
                centimos,
                respuesta,
            } => {
                let saldo = saldos.entry(cuenta).or_default();
                let resultado = match saldo.checked_sub(centimos) {
                    Some(queda) => {
                        *saldo = queda;
                        Ok(queda)
                    }
                    None => Err(*saldo),
                };
                let _ = respuesta.send(resultado);
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let banco = Banco::abrir();
    banco.ingresar("Ana", 1000).await;
    let otro = banco.clone();
    let (a, b) = tokio::join!(banco.retirar("Ana", 700), otro.retirar("Ana", 700));
    println!("Uno sí y otro no: {}", a.is_ok() ^ b.is_ok());
    println!("{:?}", banco.retirar("Ana", 1).await);
}
