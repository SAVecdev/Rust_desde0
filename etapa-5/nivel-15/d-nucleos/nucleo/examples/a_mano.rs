//! Dos tareas que se ceden el turno, con el cambio de contexto a la vista.
#![no_std]
#![no_main]

use core::arch::naked_asm;
use core::cell::UnsafeCell;
use nucleo::{entrada, linea};

entrada!(principal);

/// Lo que una función promete no estropear, más por dónde volver.
#[repr(C)]
struct Contexto {
    ra: usize,
    sp: usize,
    s: [usize; 12],
}

/// Guarda el contexto en `de` y sigue por donde se quedó `a`.
///
/// # Safety
/// `a` debe venir de otra llamada a `cambiar`, o de un contexto preparado a mano
/// con una pila válida.
#[unsafe(naked)]
unsafe extern "C" fn cambiar(de: *mut Contexto, a: *const Contexto) {
    naked_asm!(
        "sd ra, 0(a0)",
        "sd sp, 8(a0)",
        "sd s0, 16(a0)",
        "sd s1, 24(a0)",
        "sd s2, 32(a0)",
        "sd s3, 40(a0)",
        "sd s4, 48(a0)",
        "sd s5, 56(a0)",
        "sd s6, 64(a0)",
        "sd s7, 72(a0)",
        "sd s8, 80(a0)",
        "sd s9, 88(a0)",
        "sd s10, 96(a0)",
        "sd s11, 104(a0)",
        "ld ra, 0(a1)",
        "ld sp, 8(a1)",
        "ld s0, 16(a1)",
        "ld s1, 24(a1)",
        "ld s2, 32(a1)",
        "ld s3, 40(a1)",
        "ld s4, 48(a1)",
        "ld s5, 56(a1)",
        "ld s6, 64(a1)",
        "ld s7, 72(a1)",
        "ld s8, 80(a1)",
        "ld s9, 88(a1)",
        "ld s10, 96(a1)",
        "ld s11, 104(a1)",
        "ret", // vuelve a donde diga el `ra` recién cargado
    )
}

struct Global<T>(UnsafeCell<T>);
// SAFETY: un procesador, sin interrupciones y con turnos cedidos a mano.
unsafe impl<T> Sync for Global<T> {}

const VACIO: Contexto = Contexto {
    ra: 0,
    sp: 0,
    s: [0; 12],
};
static CONTEXTOS: [Global<Contexto>; 2] = [const { Global(UnsafeCell::new(VACIO)) }; 2];

#[repr(align(16))]
struct Pila(#[expect(dead_code, reason = "solo importa su dirección")] [u8; 8192]);
static PILA: Global<Pila> = Global(UnsafeCell::new(Pila([0; 8192])));

fn ceder(yo: usize) {
    // SAFETY: el otro contexto está preparado o guardado, y los dos duran siempre.
    unsafe { cambiar(CONTEXTOS[yo].0.get(), CONTEXTOS[1 - yo].0.get()) };
}

fn principal() {
    // SAFETY: nadie usa todavía ese contexto ni esa pila.
    unsafe {
        *CONTEXTOS[1].0.get() = Contexto {
            ra: segunda as *const () as usize,
            sp: PILA.0.get().add(1) as usize,
            s: [0; 12],
        };
    }
    for n in 1..=3 {
        linea!("primera: {n}");
        ceder(0);
    }
}

extern "C" fn segunda() -> ! {
    let mut letra = b'a';
    loop {
        linea!("    segunda: {}", char::from(letra));
        letra += 1;
        ceder(1);
    }
}
