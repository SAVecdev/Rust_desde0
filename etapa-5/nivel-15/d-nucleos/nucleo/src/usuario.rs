//! Lo que puede usar un programa sin privilegios: pedir cosas al núcleo.
//!
//! Aquí no hay acceso a la consola ni a la memoria del núcleo. Solo `ecall`.
use core::arch::asm;
use core::fmt;

/// Lo que se le puede pedir al núcleo. El número viaja en el registro a7.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Peticion {
    Escribir = 1,
    Ceder,
    Dormir,
    Salir,
    Tecla,
    Lanzar,
    Parar,
    Informe,
    Apagar,
}

impl Peticion {
    pub fn desde(numero: usize) -> Option<Self> {
        use Peticion::*;
        [
            Escribir, Ceder, Dormir, Salir, Tecla, Lanzar, Parar, Informe, Apagar,
        ]
        .into_iter()
        .find(|p| *p as usize == numero)
    }
}

/// Lo que devuelve el núcleo cuando dice que no.
pub const NO: usize = usize::MAX;

fn pedir(que: Peticion, a: usize, b: usize) -> usize {
    let respuesta;
    // SAFETY: `ecall` pasa el control al núcleo, que devuelve todos los
    // registros como estaban salvo a0, donde deja la respuesta.
    unsafe {
        asm!("ecall", in("a7") que as usize, inlateout("a0") a => respuesta, in("a1") b);
    }
    respuesta
}

/// Pide que se escriba un trozo de memoria. No comprueba nada: eso le toca al núcleo.
pub fn escribir_crudo(direccion: usize, largo: usize) -> Option<usize> {
    Some(pedir(Peticion::Escribir, direccion, largo)).filter(|r| *r != NO)
}
pub fn ceder() {
    pedir(Peticion::Ceder, 0, 0);
}
pub fn dormir(ms: usize) {
    pedir(Peticion::Dormir, ms, 0);
}
pub fn salir() -> ! {
    loop {
        pedir(Peticion::Salir, 0, 0);
    }
}
/// Espera hasta que se pulse una tecla.
pub fn tecla() -> u8 {
    pedir(Peticion::Tecla, 0, 0) as u8
}
/// Pone en marcha otro programa y devuelve su número.
pub fn lanzar(nombre: &str) -> Option<usize> {
    Some(pedir(
        Peticion::Lanzar,
        nombre.as_ptr().addr(),
        nombre.len(),
    ))
    .filter(|r| *r != NO)
}
pub fn parar(numero: usize) -> bool {
    pedir(Peticion::Parar, numero, 0) != NO
}
pub fn informe() {
    pedir(Peticion::Informe, 0, 0);
}
/// Apaga la máquina con ese código. Cero significa que todo ha ido bien.
pub fn apagar(codigo: usize) {
    pedir(Peticion::Apagar, codigo, 0);
}

pub struct Salida;

impl fmt::Write for Salida {
    fn write_str(&mut self, texto: &str) -> fmt::Result {
        escribir_crudo(texto.as_ptr().addr(), texto.len())
            .map(drop)
            .ok_or(fmt::Error)
    }
}

/// Como `linea!`, pero para programas sin privilegios.
#[macro_export]
macro_rules! di {
    ($($a:tt)*) => {{
        use core::fmt::Write;
        let _ = writeln!($crate::usuario::Salida, $($a)*);
    }};
}
