use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::Duration;

#[derive(Default)]
struct Estado {
    lista: bool,
    despertador: Option<Waker>,
}

pub struct Alarma(Arc<Mutex<Estado>>);

impl Alarma {
    pub fn nueva(plazo: Duration) -> Self {
        let estado = Arc::new(Mutex::new(Estado::default()));
        let suyo = Arc::clone(&estado);
        thread::spawn(move || {
            thread::sleep(plazo);
            let mut e = suyo.lock().unwrap();
            e.lista = true;
            if let Some(d) = e.despertador.take() {
                d.wake();
            }
        });
        Self(estado)
    }
}

impl Future for Alarma {
    type Output = &'static str;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut e = self.0.lock().unwrap();
        if e.lista {
            return Poll::Ready("riiing");
        }
        println!("  todavía no, me quedo el despertador");
        e.despertador = Some(cx.waker().clone());
        Poll::Pending
    }
}

#[tokio::main]
async fn main() {
    println!("{}", Alarma::nueva(Duration::from_millis(50)).await);
}
