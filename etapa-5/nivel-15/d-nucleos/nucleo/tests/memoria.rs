//! Se ejecuta dentro de la máquina emulada: `cargo test --test memoria`.
#![no_std]
#![no_main]

extern crate alloc;

use alloc::{boxed::Box, vec::Vec};
use nucleo::monton::MONTON;
use nucleo::paginas::{Espacio, Hoja, PAGINA, Permisos, libres};
use nucleo::{entrada, linea};

entrada!(pruebas);

fn pruebas() {
    for (nombre, prueba) in [
        ("el montón se recompone", monton_se_recompone as fn()),
        ("el montón respeta los datos ajenos", monton_no_pisa),
        ("una página usada vuelve a cero", pagina_a_cero),
        ("traducir y denegar", traducir),
        ("soltar un espacio lo devuelve todo", nada_se_pierde),
    ] {
        prueba();
        linea!("bien: {nombre}");
    }
}

fn monton_se_recompone() {
    let antes = MONTON.0.con(|l| l.huecos());
    let mut cajas: Vec<_> = (0..100u64).map(|n| Some(Box::new([n; 7]))).collect();
    for i in (0..100).step_by(2) {
        cajas[i] = None; // agujeros alternos
    }
    assert!(MONTON.0.con(|l| l.huecos()).0 > 40);
    drop(cajas);
    assert_eq!(MONTON.0.con(|l| l.huecos()), antes);
}

fn monton_no_pisa() {
    let mut vivos: Vec<Vec<u8>> = Vec::new();
    let mut azar = 7u32;
    for vuelta in 0..2000u32 {
        azar = azar.wrapping_mul(1_103_515_245).wrapping_add(12345);
        let largo = (azar >> 16) as usize % 300;
        if vivos.len() > 40 {
            let v = vivos.swap_remove(largo % vivos.len());
            assert!(v.iter().all(|b| *b == v[0]), "alguien ha pisado un bloque");
        }
        vivos.push(alloc::vec![vuelta as u8; largo + 1]);
    }
}

fn pagina_a_cero() {
    let mut a = Hoja::nueva().expect("hay memoria");
    let donde = a.direccion();
    a.bytes().fill(0xaa);
    drop(a);
    let mut b = Hoja::nueva().expect("hay memoria");
    assert_eq!(b.direccion(), donde, "la página se reutiliza");
    assert!(b.bytes().iter().all(|b| *b == 0));
}

fn traducir() {
    let mut e = Espacio::nuevo().expect("hay memoria");
    let v = 0x1234_5000;
    assert!(e.traducir(v).is_none());
    e.estrenar(v, Permisos::LEER).expect("hay memoria");
    let (fisica, permisos) = e.traducir(v + 0x678).expect("ya existe");
    assert_eq!(fisica % PAGINA, 0x678);
    assert!(permisos.incluye(Permisos::LEER) && !permisos.incluye(Permisos::ESCRIBIR));
    assert!(e.traducir(v + PAGINA).is_none());
    assert!(e.copiar(v + 4090, 6).is_some());
    assert!(
        e.copiar(v + 4090, 7).is_none(),
        "el último byte ya no es suyo"
    );
    assert!(
        e.copiar(usize::MAX - 2, 10).is_none(),
        "ni siquiera da la vuelta"
    );
}

fn nada_se_pierde() {
    let antes = libres();
    for i in 0..50 {
        let mut e = Espacio::nuevo().expect("hay memoria");
        e.estrenar(0x4000_0000 + i * (1 << 21), Permisos::LEER)
            .expect("hay memoria");
    }
    assert_eq!(libres(), antes);
}
