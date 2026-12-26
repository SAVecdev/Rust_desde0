use futures::stream::{self, StreamExt};
use std::time::Duration;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

trait Fuente {
    async fn pedir(&self, pagina: u32) -> Result<String, String>;
}

#[derive(Debug, PartialEq)]
enum Estado {
    Bien(String),
    Mal(String),
    SinHacer,
}

async fn con_reintentos(fuente: &impl Fuente, pagina: u32) -> Estado {
    let mut ultimo = String::new();
    for _ in 0..3 {
        match timeout(Duration::from_secs(1), fuente.pedir(pagina)).await {
            Ok(Ok(texto)) => return Estado::Bien(texto),
            Ok(Err(motivo)) => ultimo = motivo,
            Err(_) => ultimo = "no contesta".into(),
        }
    }
    Estado::Mal(ultimo)
}

async fn descargar_todo(
    fuente: &impl Fuente,
    paginas: &[u32],
    a_la_vez: usize,
    parar: &CancellationToken,
) -> Vec<(u32, Estado)> {
    stream::iter(paginas)
        .map(|&pagina| async move {
            if parar.is_cancelled() {
                return (pagina, Estado::SinHacer);
            }
            (pagina, con_reintentos(fuente, pagina).await)
        })
        .buffered(a_la_vez.max(1))
        .collect()
        .await
}

struct Guion;

impl Fuente for Guion {
    async fn pedir(&self, pagina: u32) -> Result<String, String> {
        tokio::time::sleep(Duration::from_millis(100)).await;
        match pagina {
            3 => std::future::pending().await,
            5 => Err("no existe".into()),
            n => Ok(format!("p{n}")),
        }
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let r = descargar_todo(&Guion, &[1, 5, 2], 2, &CancellationToken::new()).await;
    println!("{r:?}");
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use tokio::time::{Instant, sleep};

    #[tokio::test(start_paused = true)]
    async fn en_orden_con_limite_y_plazos() {
        let inicio = Instant::now();
        let r = descargar_todo(&Guion, &[1, 2, 3, 4], 2, &CancellationToken::new()).await;
        let numeros: Vec<u32> = r.iter().map(|(p, _)| *p).collect();
        assert_eq!(numeros, [1, 2, 3, 4]);
        assert_eq!(r[2].1, Estado::Mal("no contesta".into()));
        // 1 y 2 acaban en 100. La 3 agota tres plazos de un segundo.
        assert_eq!(inicio.elapsed(), Duration::from_millis(3100));
    }

    #[tokio::test(start_paused = true)]
    async fn al_cancelar_termina_lo_empezado_y_cuenta_el_resto() {
        let parar = CancellationToken::new();
        let paginas: Vec<u32> = (10..20).collect();
        let (r, ()) = tokio::join!(descargar_todo(&Guion, &paginas, 2, &parar), async {
            sleep(Duration::from_millis(150)).await;
            parar.cancel();
        });
        let bien = r
            .iter()
            .filter(|(_, e)| matches!(e, Estado::Bien(_)))
            .count();
        let sin_hacer = r.iter().filter(|(_, e)| *e == Estado::SinHacer).count();
        assert_eq!((bien, sin_hacer, r.len()), (4, 6, 10));
    }
}
