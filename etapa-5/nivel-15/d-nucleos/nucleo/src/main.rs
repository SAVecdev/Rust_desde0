//! El núcleo completo, con un intérprete de órdenes y varios programas de prueba.
#![no_std]
#![no_main]

use nucleo::usuario::{self, ceder, dormir, escribir_crudo, lanzar, salir, tecla};
use nucleo::{di, entrada, linea, paginas, tareas};

entrada!(principal);

const PROGRAMAS: &[tareas::Programa] = &[
    ("ordenes", ordenes),
    ("contador", contador),
    ("glotona", glotona),
    ("traviesa", traviesa),
    ("curiosa", curiosa),
    ("honda", honda),
];

fn principal() {
    drop(paginas::Hoja::nueva());
    linea!("núcleo en marcha, {} páginas libres", paginas::libres());
    tareas::repartir(PROGRAMAS, &["ordenes"]);
}

/// Lee órdenes del teclado y las cumple pidiéndoselo al núcleo.
fn ordenes() -> ! {
    let mut memoria = [0u8; 64];
    loop {
        di!("? lanzar NOMBRE | parar Nº | tareas | apagar");
        let linea = leer_linea(&mut memoria);
        match linea.split_once(' ').unwrap_or((linea, "")) {
            ("lanzar", nombre) => match lanzar(nombre) {
                Some(n) => di!("{nombre} es la número {n}"),
                None => di!("no conozco «{nombre}»"),
            },
            ("parar", n) => {
                let parada = n.parse().is_ok_and(usuario::parar);
                di!("{}", if parada { "parada" } else { "no está" });
            }
            ("tareas", _) => usuario::informe(),
            ("apagar", _) => {
                di!("hasta luego");
                usuario::apagar(0);
            }
            ("", _) => {}
            (otra, _) => di!("no entiendo «{otra}»"),
        }
    }
}

fn leer_linea(memoria: &mut [u8]) -> &str {
    let mut n: usize = 0;
    loop {
        match tecla() {
            b'\r' | b'\n' => break,
            8 | 127 => n = n.saturating_sub(1),
            t if n < memoria.len() => {
                memoria[n] = t;
                n += 1;
            }
            _ => {}
        }
    }
    str::from_utf8(&memoria[..n]).unwrap_or("").trim()
}

/// Cuenta despacio y termina.
fn contador() -> ! {
    for n in 1..=3 {
        di!("  contador: {n}");
        dormir(400);
    }
    salir()
}

/// No cede nunca. El reloj se lo quita.
fn glotona() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Intenta escribir directamente en el puerto serie.
fn traviesa() -> ! {
    // SAFETY: ninguna. Es justo lo que el núcleo debe impedir.
    unsafe { (0x1000_0000 as *mut u8).write_volatile(b'X') };
    salir()
}

/// Le pide al núcleo que escriba la memoria del propio núcleo.
fn curiosa() -> ! {
    match escribir_crudo(0x8010_0000, 16) {
        Some(_) => di!("  curiosa: ¡he leído la memoria del núcleo!"),
        None => di!("  curiosa: el núcleo no me deja"),
    }
    salir()
}

/// Se llama a sí misma sin parar, hasta agotar la pila.
fn honda() -> ! {
    #[expect(unconditional_recursion, reason = "de eso se trata")]
    fn bajar(n: usize) -> usize {
        let relleno = core::hint::black_box([n; 64]);
        ceder();
        bajar(n + 1) + relleno[0]
    }
    di!("  honda: {}", bajar(0));
    salir()
}
