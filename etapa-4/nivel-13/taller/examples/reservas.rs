//! Cuenta las reservas de memoria de cada manera de hacer lo mismo.

use bumpalo::Bump;
use std::alloc::{GlobalAlloc, Layout, System};
use std::borrow::Cow;
use std::fmt::Write;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// El asignador del sistema, con un contador delante.
struct Contador;

static RESERVAS: AtomicU64 = AtomicU64::new(0);

// SAFETY: todo se delega en `System`, que cumple el contrato. Contar no
// reserva memoria ni puede entrar en pánico.
unsafe impl GlobalAlloc for Contador {
    unsafe fn alloc(&self, forma: Layout) -> *mut u8 {
        RESERVAS.fetch_add(1, Relaxed);
        // SAFETY: quien llama cumple el contrato de `alloc`.
        unsafe { System.alloc(forma) }
    }

    unsafe fn dealloc(&self, puntero: *mut u8, forma: Layout) {
        // SAFETY: `puntero` salió de `System` con esta misma forma.
        unsafe { System.dealloc(puntero, forma) }
    }

    unsafe fn realloc(&self, puntero: *mut u8, forma: Layout, nuevo: usize) -> *mut u8 {
        RESERVAS.fetch_add(1, Relaxed);
        // SAFETY: igual que en `dealloc`.
        unsafe { System.realloc(puntero, forma, nuevo) }
    }
}

#[global_allocator]
static ASIGNADOR: Contador = Contador;

fn contar<T>(nombre: &str, f: impl FnOnce() -> T) -> T {
    let antes = RESERVAS.load(Relaxed);
    let resultado = f();
    let reservas = RESERVAS.load(Relaxed) - antes;
    println!("{nombre:<30}{reservas:>6} reservas");
    resultado
}

/// Quita los guiones. Si no hay ninguno, devuelve el mismo texto.
fn sin_guiones(isbn: &str) -> Cow<'_, str> {
    if isbn.contains('-') {
        isbn.replace('-', "").into()
    } else {
        isbn.into()
    }
}

fn main() {
    contar("push de uno en uno", || {
        let mut v = Vec::new();
        for i in 0..1000 {
            v.push(i);
        }
        v
    });
    contar("with_capacity", || {
        let mut v = Vec::with_capacity(1000);
        for i in 0..1000 {
            v.push(i);
        }
        v
    });
    contar("collect", || (0..1000).collect::<Vec<i32>>());

    let mut letras = 0;
    contar("format! en cada vuelta", || {
        for i in 0..1000 {
            letras += format!("libro {i}").len();
        }
    });
    contar("un String reutilizado", || {
        let mut texto = String::new();
        for i in 0..1000 {
            texto.clear();
            write!(texto, "libro {i}").expect("escribir en un String no falla");
            letras += texto.len();
        }
    });
    println!("{letras} letras");

    let isbn = ["9780306406157", "978-0-306-40615-7", "9788437604947"];
    contar("replace siempre", || isbn.map(|i| i.replace('-', "")));
    contar("Cow", || isbn.map(sin_guiones));

    contar("mil String", || {
        (0..1000).map(|i| i.to_string()).collect::<Vec<_>>()
    });
    let arena = contar("una arena", Bump::new);
    contar("mil textos en la arena", || {
        let mut v = bumpalo::collections::Vec::with_capacity_in(1000, &arena);
        for i in 0..1000 {
            v.push(bumpalo::format!(in &arena, "{}", i).into_bump_str());
        }
        assert_eq!(v[999], "999");
    });
}
