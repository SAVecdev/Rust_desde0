use loom::sync::Arc;
use loom::sync::atomic::{AtomicU32, Ordering};
use loom::thread;
use std::sync::atomic::AtomicUsize;

static ORDENES: AtomicUsize = AtomicUsize::new(0);

fn main() {
    loom::model(|| {
        ORDENES.fetch_add(1, Ordering::Relaxed);
        let c = Arc::new(AtomicU32::new(0));
        let otro = Arc::clone(&c);
        let hilo = thread::spawn(move || {
            otro.fetch_add(1, Ordering::SeqCst);
        });
        c.fetch_add(1, Ordering::SeqCst);
        hilo.join().unwrap();
        assert_eq!(c.load(Ordering::SeqCst), 2);
    });
    println!(
        "fetch_add aguanta en {} órdenes",
        ORDENES.load(Ordering::Relaxed)
    );
}
