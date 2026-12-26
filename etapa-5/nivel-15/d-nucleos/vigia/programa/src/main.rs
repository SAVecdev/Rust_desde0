//! Se ejecuta **dentro** del núcleo de Linux cada vez que alguien abre un archivo.
#![no_std]
#![no_main]

use aya_ebpf::{
    helpers::{bpf_get_current_comm, bpf_get_current_pid_tgid, bpf_probe_read_user_str_bytes},
    macros::{map, tracepoint},
    maps::{Array, RingBuf},
    programs::TracePointContext,
};

#[path = "../../src/suceso.rs"]
mod suceso;
use suceso::Suceso;

/// Buzón de 256 KiB entre el núcleo y nuestro programa.
#[map]
static SUCESOS: RingBuf = RingBuf::with_byte_size(256 * 1024, 0);

/// Una casilla: cuántos sucesos no cupieron.
#[map]
static PERDIDOS: Array<u64> = Array::with_max_entries(1, 0);

#[tracepoint]
pub fn al_abrir(ctx: TracePointContext) -> u32 {
    anotar(&ctx).unwrap_or(0)
}

fn anotar(ctx: &TracePointContext) -> Result<u32, i64> {
    // La posición sale de /sys/kernel/tracing/events/syscalls/sys_enter_openat/format
    // SAFETY: en la posición 24 de este suceso está la dirección del nombre.
    let nombre: *const u8 = unsafe { ctx.read_at(24)? };

    let Some(mut hueco) = SUCESOS.reserve::<Suceso>(0) else {
        if let Some(cuenta) = PERDIDOS.get_ptr_mut(0) {
            // SAFETY: el verificador ha comprobado que el puntero no es nulo.
            unsafe { *cuenta += 1 };
        }
        return Ok(0);
    };
    let suceso = hueco.as_mut_ptr();
    // SAFETY: `suceso` apunta a un hueco reservado para nosotros. Se rellena entero
    // antes de entregarlo: `write_bytes` pone a cero lo que no se escriba después.
    unsafe {
        suceso.write_bytes(0, 1);
        (*suceso).pid = (bpf_get_current_pid_tgid() >> 32) as u32;
        (*suceso).programa = bpf_get_current_comm().unwrap_or_default();
        let _ = bpf_probe_read_user_str_bytes(nombre, &mut (*suceso).archivo);
    }
    hueco.submit(0);
    Ok(0)
}

/// Algunas funciones de ayuda del núcleo solo se dejan usar a programas con licencia GPL.
#[unsafe(no_mangle)]
#[unsafe(link_section = "license")]
static LICENCIA: [u8; 13] = *b"Dual MIT/GPL\0";

#[panic_handler]
fn panico(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
