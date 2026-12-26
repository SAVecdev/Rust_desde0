use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

struct Timbre(Thread);

impl Wake for Timbre {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn ejecutar<F: Future>(futuro: F) -> F::Output {
    let mut futuro = pin!(futuro);
    let despertador = Waker::from(Arc::new(Timbre(thread::current())));
    let mut cx = Context::from_waker(&despertador);
    loop {
        match futuro.as_mut().poll(&mut cx) {
            Poll::Ready(valor) => return valor,
            Poll::Pending => thread::park(),
        }
    }
}

async fn esperar(milis: u64) -> u64 {
    let hasta = Instant::now() + Duration::from_millis(milis);
    std::future::poll_fn(move |cx| {
        if Instant::now() >= hasta {
            return Poll::Ready(());
        }
        let d = cx.waker().clone();
        thread::spawn(move || {
            thread::sleep(hasta.saturating_duration_since(Instant::now()));
            d.wake();
        });
        Poll::Pending
    })
    .await;
    milis
}

fn main() {
    let total = ejecutar(async {
        let a = esperar(30).await;
        let b = esperar(20).await;
        a + b
    });
    println!("{total}, sin Tokio");
}
