//! Mira la memoria a través de una tabla de páginas, sin salir del núcleo.
#![no_std]
#![no_main]

use core::arch::asm;
use nucleo::exclusiva::Exclusiva;
use nucleo::paginas::{self, Espacio, Permisos};
use nucleo::trampa::{self, Causa, Marco};
use nucleo::{entrada, linea};

entrada!(principal);

const ZONA: usize = 0x5000_0000;
static ESPACIO: Exclusiva<Option<Espacio>> = Exclusiva::new(None);

fn principal() {
    let mut espacio = Espacio::nuevo().expect("hay memoria");
    espacio
        .estrenar(ZONA, Permisos::LEER | Permisos::ESCRIBIR)
        .expect("hay memoria");
    let (fisica, _) = espacio.traducir(ZONA + 0x18).expect("recién creada");
    linea!("virtual {:#x} → física {fisica:#x}", ZONA + 0x18);

    let satp = espacio.satp();
    ESPACIO.con(|e| *e = Some(espacio));
    trampa::instalar(poner_pagina);

    escribir(satp, ZONA + 0x18, 1234);
    // SAFETY: `traducir` dice que ahí está la página recién escrita.
    linea!("en la física hay {}", unsafe {
        (fisica as *const usize).read_volatile()
    });

    let antes = paginas::libres();
    for i in 0..3 {
        escribir(satp, ZONA + 0x10_0000 + i * 8, i);
    }
    linea!("tres escrituras, {} página más", antes - paginas::libres());
    linea!("fuera de la zona:");
    escribir(satp, 0x6000_0000, 0);
}

/// Si el fallo cae cerca de la zona, añade la página que falta y se reintenta.
fn poner_pagina(causa: Causa, marco: &mut Marco) {
    match causa {
        Causa::Escribir(d) if (ZONA..ZONA + 0x20_0000).contains(&d) => {
            linea!("  falta la página de {d:#x}: la pongo");
            let puesta = ESPACIO.con(|e| {
                e.as_mut()?
                    .estrenar(d & !0xfff, Permisos::LEER | Permisos::ESCRIBIR)
            });
            assert!(puesta.is_some(), "sin memoria");
        }
        otra => trampa::contar_y_apagar(otra, marco),
    }
}

/// Escribe pasando por la tabla de páginas `satp`.
fn escribir(satp: usize, direccion: usize, valor: usize) {
    const COMO_USUARIO: usize = 1 << 17; // MPRV
    const QUIEN: usize = 0b11 << 11; // MPP: a cero, un programa sin privilegios
    // SAFETY: con MPRV encendido, solo la instrucción `sd` usa la traducción.
    // Se apaga justo después, y ninguna otra memoria se toca entre medias.
    unsafe {
        asm!(
            "csrw satp, {satp}",
            "sfence.vma",
            "csrc mstatus, {quien}",
            "csrs mstatus, {como}",
            "sd   {valor}, 0({direccion})",
            "csrc mstatus, {como}",
            satp = in(reg) satp,
            quien = in(reg) QUIEN,
            como = in(reg) COMO_USUARIO,
            valor = in(reg) valor,
            direccion = in(reg) direccion,
        );
    }
}
