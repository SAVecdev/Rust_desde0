//! Una biblioteca escrita en C, con una interfaz segura en Rust.

mod crudo {
    use std::ffi::c_int;

    #[repr(C)]
    #[derive(Default)]
    pub struct Resumen {
        pub minimo: f64,
        pub maximo: f64,
        pub media: f64,
    }

    unsafe extern "C" {
        /// Declarada en `c/medidas.h`.
        pub unsafe fn medidas_resumir(
            datos: *const f64,
            cuantos: usize,
            salida: *mut Resumen,
        ) -> c_int;
    }
}

include!(concat!(env!("OUT_DIR"), "/unidades.rs"));

/// El menor, el mayor y la media de unos datos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resumen {
    pub minimo: f64,
    pub maximo: f64,
    pub media: f64,
}

/// Resume los datos, o devuelve `None` si no hay ninguno.
pub fn resumir(datos: &[f64]) -> Option<Resumen> {
    let mut salida = crudo::Resumen::default();
    // SAFETY: `datos` da un puntero a `datos.len()` valores que la función
    // solo lee. `salida` es nuestra, tiene la misma forma que el struct de C
    // y nadie guarda su dirección al terminar.
    let codigo = unsafe { crudo::medidas_resumir(datos.as_ptr(), datos.len(), &raw mut salida) };
    (codigo == 0).then_some(Resumen {
        minimo: salida.minimo,
        maximo: salida.maximo,
        media: salida.media,
    })
}

/// Cuántos metros mide una unidad de `unidades.txt`.
pub fn metros(unidad: &str) -> Option<f64> {
    UNIDADES
        .iter()
        .find(|(nombre, _)| *nombre == unidad)
        .map(|(_, metros)| *metros)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn c_resume_lo_mismo_que_rust() {
        let r = resumir(&[2.0, -1.0, 5.0]).unwrap();
        assert_eq!((r.minimo, r.maximo, r.media), (-1.0, 5.0, 2.0));
        assert_eq!(resumir(&[]), None);
    }

    #[test]
    fn la_tabla_sale_del_archivo() {
        assert_eq!(metros("pie"), Some(0.3048));
        assert_eq!(metros("legua"), None);
        assert_eq!(UNIDADES.len(), 3);
    }
}
