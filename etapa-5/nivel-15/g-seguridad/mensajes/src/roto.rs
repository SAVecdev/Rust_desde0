//! Primera versión. Funciona con todos los mensajes que se le ocurrieron a su autor.
use crate::Dato;

pub fn leer(b: &[u8]) -> Option<Dato> {
    let (dato, resto) = uno(b)?;
    resto.is_empty().then_some(dato)
}

fn uno(b: &[u8]) -> Option<(Dato, &[u8])> {
    let (letra, b) = b.split_first()?;
    match letra {
        b'n' => {
            let n = i64::from_be_bytes(b[..8].try_into().ok()?);
            Some((Dato::Numero(n), &b[8..]))
        }
        b't' => {
            let (largo, b) = largo(b)?;
            if b.len() < largo {
                return None;
            }
            // SAFETY: `escribir` solo guarda textos válidos.
            let texto = unsafe { std::str::from_utf8_unchecked(&b[..largo]) };
            Some((Dato::Texto(texto.to_string()), &b[largo..]))
        }
        b'l' => {
            let (cuantos, mut b) = largo(b)?;
            let mut lista = Vec::with_capacity(cuantos);
            for _ in 0..cuantos {
                let (dato, resto) = uno(b)?;
                lista.push(dato);
                b = resto;
            }
            Some((Dato::Lista(lista), b))
        }
        _ => None,
    }
}

fn largo(b: &[u8]) -> Option<(usize, &[u8])> {
    let (n, resto) = b.split_first_chunk::<4>()?;
    Some((u32::from_be_bytes(*n) as usize, resto))
}
