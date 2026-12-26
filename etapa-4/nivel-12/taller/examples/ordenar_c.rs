use std::ffi::{c_int, c_void};

unsafe extern "C" {
    unsafe fn qsort(
        base: *mut c_void,
        cuantos: usize,
        tamano: usize,
        comparar: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int,
    );
}

/// # Safety
///
/// Los dos punteros deben apuntar a un `i32` válido.
unsafe extern "C" fn comparar(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: lo promete quien llama.
    let (a, b) = unsafe { (*a.cast::<i32>(), *b.cast::<i32>()) };
    a.cmp(&b) as c_int
}

/// Ordena con la función de C.
pub fn ordenar(v: &mut [i32]) {
    // SAFETY: `base`, `cuantos` y `tamano` describen `v`, prestada en
    // exclusiva. `qsort` solo intercambia elementos enteros y llama a
    // `comparar` con direcciones de elementos de `v`.
    unsafe { qsort(v.as_mut_ptr().cast(), v.len(), size_of::<i32>(), comparar) }
}

fn main() {
    let mut v = [30, -4, 12, 7];
    ordenar(&mut v);
    println!("{v:?}");
}
