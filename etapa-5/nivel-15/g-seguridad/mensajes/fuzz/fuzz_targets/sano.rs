#![no_main]
//! Que no se caiga y que, si acepta un mensaje, al reescribirlo salga idéntico.
libfuzzer_sys::fuzz_target!(|b: &[u8]| {
    if let Ok(dato) = mensajes::sano::leer(b) {
        let mut otra_vez = Vec::new();
        mensajes::escribir(&dato, &mut otra_vez);
        assert_eq!(b, otra_vez, "hay dos maneras de escribir lo mismo");
    }
});
