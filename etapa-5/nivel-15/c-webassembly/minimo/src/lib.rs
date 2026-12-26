//! Funciones que se llaman desde fuera de Rust, sin bibliotecas.

/// Los números simples cruzan la frontera tal cual.
// SAFETY: ningún otro símbolo del módulo se llama así.
#[unsafe(no_mangle)]
pub extern "C" fn sumar(a: i32, b: i32) -> i32 {
    a.wrapping_add(b)
}

/// Reserva `largo` bytes dentro del módulo y devuelve dónde empiezan.
#[unsafe(no_mangle)]
pub extern "C" fn reservar(largo: usize) -> *mut u8 {
    Box::into_raw(vec![0_u8; largo].into_boxed_slice()).cast()
}

/// Devuelve la memoria pedida con `reservar`.
///
/// # Safety
/// `inicio` y `largo` deben venir de una llamada a `reservar`, y no se puede
/// liberar dos veces.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn liberar(inicio: *mut u8, largo: usize) {
    // SAFETY: quien llama promete que es la pareja que entregó `reservar`.
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(inicio, largo)) });
}

/// Cuenta las vocales de un texto que alguien escribió en nuestra memoria.
///
/// # Safety
/// Debe haber `largo` bytes legibles a partir de `inicio`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vocales(inicio: *const u8, largo: usize) -> i32 {
    // SAFETY: lo promete quien llama.
    let bytes = unsafe { std::slice::from_raw_parts(inicio, largo) };
    let Ok(texto) = std::str::from_utf8(bytes) else {
        return -1;
    };
    texto
        .chars()
        .filter(|c| "aeiouáéíóúüAEIOUÁÉÍÓÚÜ".contains(*c))
        .count() as i32
}

/// Provoca un fallo a propósito.
#[unsafe(no_mangle)]
pub extern "C" fn dividir(a: i32, b: i32) -> i32 {
    a / b
}
