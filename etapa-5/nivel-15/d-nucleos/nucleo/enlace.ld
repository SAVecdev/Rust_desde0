/* Dónde va cada cosa. La memoria de la máquina «virt» empieza en 0x8000_0000. */
OUTPUT_ARCH(riscv)
ENTRY(_arranque)

SECTIONS
{
    . = 0x80000000;

    .text : { KEEP(*(.arranque)) *(.text .text.*) }
    . = ALIGN(4096);
    _fin_codigo = .;

    .rodata : { *(.rodata .rodata.* .srodata .srodata.*) }
    . = ALIGN(4096);
    _fin_constantes = .;

    .data : { *(.data .data.* .sdata .sdata.*) }

    .bss (NOLOAD) : ALIGN(8) {
        _inicio_bss = .;
        *(.bss .bss.* .sbss .sbss.* COMMON)
        . = ALIGN(8);
        _fin_bss = .;
    }

    .pilas (NOLOAD) : ALIGN(16) {
        . += 64K;
        _pila_nucleo = .;
        . += 32K;
        _pila_trampas = .;
    }

    . = ALIGN(4096);
    _inicio_libre = .;

    /DISCARD/ : { *(.eh_frame .eh_frame_hdr) }
}
