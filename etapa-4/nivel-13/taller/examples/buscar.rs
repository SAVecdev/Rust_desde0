//! Buscar un byte: de uno en uno, de ocho en ocho y de treinta y dos en
//! treinta y dos.

use std::hint::black_box;
use std::time::Instant;

pub fn de_uno_en_uno(texto: &[u8], buscado: u8) -> Option<usize> {
    texto.iter().position(|b| *b == buscado)
}

/// Ocho bytes en un `u64`, sin instrucciones especiales.
pub fn de_ocho_en_ocho(texto: &[u8], buscado: u8) -> Option<usize> {
    const UNOS: u64 = u64::from_ne_bytes([0x01; 8]);
    const ALTOS: u64 = u64::from_ne_bytes([0x80; 8]);
    let patron = UNOS * u64::from(buscado);
    let (grupos, _) = texto.as_chunks::<8>();
    for (i, grupo) in grupos.iter().enumerate() {
        // Un byte a cero donde coincide.
        let x = u64::from_le_bytes(*grupo) ^ patron;
        let ceros = x.wrapping_sub(UNOS) & !x & ALTOS;
        if ceros != 0 {
            return Some(i * 8 + ceros.trailing_zeros() as usize / 8);
        }
    }
    let hecho = grupos.len() * 8;
    de_uno_en_uno(&texto[hecho..], buscado).map(|i| hecho + i)
}

/// Elige la mejor versión que admita este procesador.
pub fn vectorial(texto: &[u8], buscado: u8) -> Option<usize> {
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") {
        // SAFETY: acabamos de comprobar que hay AVX2.
        return unsafe { con_avx2(texto, buscado) };
    }
    de_ocho_en_ocho(texto, buscado)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn con_avx2(texto: &[u8], buscado: u8) -> Option<usize> {
    use std::arch::x86_64::{
        __m256i, _mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_movemask_epi8, _mm256_set1_epi8,
    };
    let patron = _mm256_set1_epi8(buscado as i8);
    let (grupos, _) = texto.as_chunks::<32>();
    for (i, grupo) in grupos.iter().enumerate() {
        // SAFETY: `grupo` tiene 32 bytes, y esta lectura no exige alineación.
        let datos = unsafe { _mm256_loadu_si256(grupo.as_ptr().cast::<__m256i>()) };
        let iguales = _mm256_movemask_epi8(_mm256_cmpeq_epi8(datos, patron)) as u32;
        if iguales != 0 {
            return Some(i * 32 + iguales.trailing_zeros() as usize);
        }
    }
    let hecho = grupos.len() * 32;
    de_ocho_en_ocho(&texto[hecho..], buscado).map(|i| hecho + i)
}

type Buscador = fn(&[u8], u8) -> Option<usize>;

fn main() {
    let versiones: [(&str, Buscador); 4] = [
        ("de uno en uno", de_uno_en_uno),
        ("de ocho en ocho", de_ocho_en_ocho),
        ("AVX2 a mano", vectorial),
        ("memchr", |t, b| memchr::memchr(b, t)),
    ];

    // Primero, que sean iguales en todas las longitudes y posiciones.
    for largo in 0..100 {
        for posicion in 0..=largo {
            let mut t = vec![b'\x80'; largo];
            if let Some(b) = t.get_mut(posicion) {
                *b = b'\n';
            }
            let esperado = (posicion < largo).then_some(posicion);
            for (nombre, buscar) in versiones {
                assert_eq!(buscar(&t, b'\n'), esperado, "{nombre}, {largo}");
            }
        }
    }
    println!("las cuatro coinciden");

    let mut texto = vec![b'a'; 1 << 20];
    texto.push(b'\n');
    for (nombre, buscar) in versiones {
        let mejor = (0..200)
            .map(|_| {
                let antes = Instant::now();
                black_box(buscar(black_box(&texto), b'\n'));
                antes.elapsed()
            })
            .min()
            .expect("hay doscientas");
        let gb = texto.len() as f64 / mejor.as_secs_f64() / 1e9;
        println!("{nombre:<18}{gb:>6.1} GB/s");
    }
}
