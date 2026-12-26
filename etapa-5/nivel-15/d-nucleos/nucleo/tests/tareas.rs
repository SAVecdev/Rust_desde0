//! Se ejecuta dentro de la máquina emulada: `cargo test --test tareas`.
#![no_std]
#![no_main]

use nucleo::usuario::{apagar, dormir, escribir_crudo, lanzar, parar, salir};
use nucleo::{di, entrada, linea, paginas, tareas};

entrada!(pruebas);

const PROGRAMAS: &[tareas::Programa] = &[
    ("jefa", jefa),
    ("glotona", glotona),
    ("traviesa", traviesa),
    ("mirona", mirona),
    ("honda", honda),
];

fn pruebas() {
    drop(paginas::Hoja::nueva());
    let antes = paginas::libres();
    // Si la glotona no soltara el procesador, esto no terminaría nunca.
    tareas::repartir(PROGRAMAS, &["jefa"]);
    assert_eq!(
        paginas::libres(),
        antes,
        "alguna tarea no ha devuelto sus páginas"
    );
    assert!(tareas::vivas().is_empty());
    linea!("bien: todas las páginas han vuelto");
}

fn comprobar(que: &str, bien: bool) {
    di!("{}: {que}", if bien { "bien" } else { "MAL" });
    if !bien {
        apagar(1);
    }
}

fn jefa() -> ! {
    let glotona = lanzar("glotona");
    dormir(50);
    comprobar("la glotona no acapara", true);
    comprobar("se puede parar", glotona.is_some_and(parar));
    comprobar("parar dos veces no", !glotona.is_some_and(parar));
    comprobar("no existe ese programa", lanzar("nadie").is_none());

    let consola_del_nucleo = 0x8010_0000;
    comprobar(
        "el núcleo no lee por encargo",
        escribir_crudo(consola_del_nucleo, 8).is_none(),
    );
    comprobar(
        "ni una dirección absurda",
        escribir_crudo(usize::MAX, 8).is_none(),
    );

    for fallona in ["traviesa", "mirona", "honda"] {
        lanzar(fallona);
        dormir(100);
    }
    comprobar("los fallos de otras no me afectan", true);
    salir()
}

fn glotona() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

fn traviesa() -> ! {
    // SAFETY: ninguna. El núcleo debe impedirlo.
    unsafe { (0x1000_0000 as *mut u8).write_volatile(b'X') };
    salir()
}

fn mirona() -> ! {
    // SAFETY: ninguna. El núcleo debe impedirlo.
    let _ = unsafe { (0x8010_0000 as *const u8).read_volatile() };
    salir()
}

fn honda() -> ! {
    #[expect(unconditional_recursion, reason = "de eso se trata")]
    fn bajar(n: usize) -> usize {
        let relleno = core::hint::black_box([n; 64]);
        bajar(n + 1) + relleno[0]
    }
    core::hint::black_box(bajar(0));
    salir()
}
