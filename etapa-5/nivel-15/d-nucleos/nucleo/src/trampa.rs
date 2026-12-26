//! Trampas: lo que hace el procesador cuando algo se sale de lo normal.
use crate::{exclusiva::Exclusiva, linea, maquina};
use core::arch::{asm, global_asm};
use core::fmt;

/// Todo lo que hay que recordar para seguir después como si nada.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Marco {
    /// Los registros x0 a x31. El x0 siempre vale cero.
    pub x: [usize; 32],
    /// Por dónde iba.
    pub pc: usize,
    /// Con qué privilegios y si admitía interrupciones.
    pub estado: usize,
    /// Qué tabla de páginas usaba.
    pub satp: usize,
}

pub const SP: usize = 2;
pub const A0: usize = 10;
pub const A1: usize = 11;
pub const A7: usize = 17;

impl Marco {
    pub const VACIO: Self = Self {
        x: [0; 32],
        pc: 0,
        estado: 0,
        satp: 0,
    };

    /// `true` si la trampa interrumpió a un programa sin privilegios.
    pub fn viene_de_usuario(&self) -> bool {
        self.estado >> 11 & 3 == 0
    }
}

global_asm!(
    ".balign 4",
    ".global _trampa",
    "_trampa:",
    "    csrrw a0, mscratch, a0", // a0 pasa a señalar el marco
    ".irp n, 1,2,3,4,5,6,7,8,9,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31",
    "    sd   x\\n, 8*\\n(a0)",
    ".endr",
    "    csrr t0, mscratch", // el a0 de verdad
    "    sd   t0, 8*10(a0)",
    "    csrr t0, mepc",
    "    sd   t0, 8*32(a0)",
    "    csrr t0, mstatus",
    "    sd   t0, 8*33(a0)",
    "    csrr t0, satp",
    "    sd   t0, 8*34(a0)",
    "    csrw mscratch, a0",
    "    la   sp, _pila_trampas", // una pila que seguro que está bien
    "    call _atender_trampa",
    "    csrr a0, mscratch", // y el camino de vuelta
    "    ld   t0, 8*32(a0)",
    "    csrw mepc, t0",
    "    ld   t0, 8*33(a0)",
    "    csrw mstatus, t0",
    "    ld   t0, 8*34(a0)",
    "    csrw satp, t0",
    "    sfence.vma",
    ".irp n, 1,2,3,4,5,6,7,8,9,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31",
    "    ld   x\\n, 8*\\n(a0)",
    ".endr",
    "    ld   a0, 8*10(a0)",
    "    mret",
    ".balign 4",
    "_trampa_doble:",
    "    la   sp, _pila_trampas",
    "    call _fallo_doble",
);

/// Por qué ha saltado la trampa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Causa {
    /// Ha pasado el plazo del reloj.
    Reloj,
    /// Un periférico reclama atención.
    Periferico,
    /// Un programa pide algo al núcleo.
    Llamada,
    Pausa,
    InstruccionIlegal,
    /// Se ha intentado ejecutar, leer o escribir en esa dirección, y no se puede.
    Ejecutar(usize),
    Leer(usize),
    Escribir(usize),
    Otra(usize),
}

impl fmt::Display for Causa {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reloj => f.write_str("el reloj"),
            Self::Periferico => f.write_str("un periférico"),
            Self::Llamada => f.write_str("una llamada al núcleo"),
            Self::Pausa => f.write_str("una pausa"),
            Self::InstruccionIlegal => f.write_str("una instrucción ilegal"),
            Self::Ejecutar(d) => write!(f, "ejecutar en {d:#x}"),
            Self::Leer(d) => write!(f, "leer en {d:#x}"),
            Self::Escribir(d) => write!(f, "escribir en {d:#x}"),
            Self::Otra(n) => write!(f, "la causa {n:#x}"),
        }
    }
}

fn causa() -> Causa {
    let (codigo, detalle): (usize, usize);
    // SAFETY: leer estos registros no cambia nada.
    unsafe { asm!("csrr {}, mcause", "csrr {}, mtval", out(reg) codigo, out(reg) detalle) };
    const INTERRUPCION: usize = 1 << 63;
    match codigo {
        c if c == INTERRUPCION | 7 => Causa::Reloj,
        c if c == INTERRUPCION | 11 => Causa::Periferico,
        8 | 9 | 11 => Causa::Llamada,
        3 => Causa::Pausa,
        2 => Causa::InstruccionIlegal,
        0 | 1 | 12 => Causa::Ejecutar(detalle),
        4 | 5 | 13 => Causa::Leer(detalle),
        6 | 7 | 15 => Causa::Escribir(detalle),
        otra => Causa::Otra(otra),
    }
}

/// Quien atiende las trampas. Lo que cambie en el marco se verá al volver.
pub type Manejador = fn(Causa, &mut Marco);

static MANEJADOR: Exclusiva<Manejador> = Exclusiva::new(contar_y_apagar);

struct MarcoActual(core::cell::UnsafeCell<Marco>);
// SAFETY: solo lo tocan las instrucciones de `_trampa`, con las interrupciones apagadas.
unsafe impl Sync for MarcoActual {}
static MARCO: MarcoActual = MarcoActual(core::cell::UnsafeCell::new(Marco::VACIO));

unsafe extern "C" {
    fn _trampa();
    fn _trampa_doble();
}

fn apuntar_a(destino: unsafe extern "C" fn()) {
    // SAFETY: los dos destinos posibles son trampas escritas aquí y alineadas a 4 bytes.
    unsafe { asm!("csrw mtvec, {}", in(reg) destino as *const ()) };
}

pub fn instalar(manejador: Manejador) {
    MANEJADOR.con(|m| *m = manejador);
    // SAFETY: `_trampa` espera encontrar aquí la dirección de un marco que dure siempre.
    unsafe { asm!("csrw mscratch, {}", in(reg) MARCO.0.get()) };
    apuntar_a(_trampa);
}

#[unsafe(no_mangle)]
extern "C" fn _atender_trampa(marco: &mut Marco) {
    // Un fallo mientras atendemos otro machacaría el marco: va por otro camino.
    apuntar_a(_trampa_doble);
    let manejador = MANEJADOR.con(|m| *m);
    manejador(causa(), marco);
    apuntar_a(_trampa);
}

#[unsafe(no_mangle)]
extern "C" fn _fallo_doble() -> ! {
    linea!("\nFALLO DOBLE: {}", causa());
    maquina::apagar(3)
}

/// El manejador más prudente: cuenta lo que ha pasado y apaga.
pub fn contar_y_apagar(causa: Causa, marco: &mut Marco) {
    linea!("\nTRAMPA: {causa}, en la instrucción {:#x}", marco.pc);
    maquina::apagar(2)
}
