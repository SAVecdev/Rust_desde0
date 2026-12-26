//! Las primeras instrucciones que ejecuta el procesador.
use core::arch::global_asm;

global_asm!(
    ".section .arranque, \"ax\"",
    ".global _arranque",
    "_arranque:",
    "    csrw mie, zero", // que nadie interrumpa todavía
    "    la   sp, _pila_nucleo",
    "    la   t0, _inicio_bss", // las variables sin valor inicial, a cero
    "    la   t1, _fin_bss",
    "1:  bgeu t0, t1, 2f",
    "    sd   zero, 0(t0)",
    "    addi t0, t0, 8",
    "    j    1b",
    "2:  call _principal", // la función marcada con `entrada!`
    "3:  wfi",
    "    j    3b",
);

/// Marca la función en la que empieza el programa.
#[macro_export]
macro_rules! entrada {
    ($funcion:path) => {
        #[unsafe(no_mangle)]
        extern "C" fn _principal() -> ! {
            let principal: fn() = $funcion;
            $crate::maquina::permitir_usuarios();
            $crate::monton::preparar();
            $crate::trampa::instalar($crate::trampa::contar_y_apagar);
            principal();
            $crate::maquina::apagar(0)
        }
    };
}
