use std::pin::Pin;
use std::time::Duration;
use tokio::time::sleep;

type EnCaja<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

trait Aviso: Send + Sync {
    fn enviar<'a>(&'a self, texto: &'a str) -> EnCaja<'a, bool>;
}

struct Correo;
struct Movil {
    cobertura: bool,
}

impl Aviso for Correo {
    fn enviar<'a>(&'a self, texto: &'a str) -> EnCaja<'a, bool> {
        Box::pin(async move {
            sleep(Duration::from_millis(5)).await;
            println!("correo: {texto}");
            true
        })
    }
}

impl Aviso for Movil {
    fn enviar<'a>(&'a self, texto: &'a str) -> EnCaja<'a, bool> {
        Box::pin(async move {
            if self.cobertura {
                println!("móvil: {texto}");
            }
            self.cobertura
        })
    }
}

#[tokio::main]
async fn main() {
    let canales: Vec<Box<dyn Aviso>> = vec![Box::new(Movil { cobertura: false }), Box::new(Correo)];
    for canal in &canales {
        if canal.enviar("la sierra ha llegado").await {
            break;
        }
    }
}
