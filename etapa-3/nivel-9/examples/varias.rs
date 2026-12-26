use std::pin::Pin;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

type Futuro = Pin<Box<dyn Future<Output = ()> + Send>>;

struct Tarea {
    futuro: Mutex<Option<Futuro>>,
    cola: Sender<Arc<Tarea>>,
}

impl Wake for Tarea {
    fn wake(self: Arc<Self>) {
        let _ = self.cola.send(Arc::clone(&self));
    }
}

struct Ejecutor {
    cola: Sender<Arc<Tarea>>,
    listas: Receiver<Arc<Tarea>>,
}

impl Ejecutor {
    fn nuevo() -> Self {
        let (cola, listas) = channel();
        Self { cola, listas }
    }

    fn lanzar(&self, f: impl Future<Output = ()> + Send + 'static) {
        let tarea = Arc::new(Tarea {
            futuro: Mutex::new(Some(Box::pin(f))),
            cola: self.cola.clone(),
        });
        let _ = self.cola.send(tarea);
    }

    fn vaciar(self) {
        drop(self.cola);
        while let Ok(tarea) = self.listas.recv() {
            let despertador = Waker::from(Arc::clone(&tarea));
            let mut hueco = tarea.futuro.lock().unwrap();
            if let Some(mut f) = hueco.take()
                && f.as_mut().poll(&mut Context::from_waker(&despertador)) == Poll::Pending
            {
                *hueco = Some(f);
            }
        }
    }
}

async fn ceder() {
    let mut cedido = false;
    std::future::poll_fn(move |cx| {
        if std::mem::replace(&mut cedido, true) {
            Poll::Ready(())
        } else {
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    })
    .await;
}

fn main() {
    let e = Ejecutor::nuevo();
    for nombre in ["ana", "luis"] {
        e.lanzar(async move {
            for paso in 1..=3 {
                println!("{nombre} da el paso {paso}");
                ceder().await;
            }
        });
    }
    e.vaciar();
}
