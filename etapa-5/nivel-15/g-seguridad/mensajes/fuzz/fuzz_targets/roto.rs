#![no_main]
//! Único criterio: que no se caiga.
libfuzzer_sys::fuzz_target!(|b: &[u8]| {
    let _ = mensajes::roto::leer(b);
});
