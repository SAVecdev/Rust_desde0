//! Un formato pequeño para mandar datos: números, textos y listas.
//!
//! ```text
//! 'n' + 8 bytes          un número
//! 't' + largo + bytes    un texto; el largo ocupa 4 bytes
//! 'l' + cuantos + datos  una lista
//! ```
pub mod roto;
pub mod sano;

#[derive(Debug, Clone, PartialEq)]
pub enum Dato {
    Numero(i64),
    Texto(String),
    Lista(Vec<Dato>),
}

pub fn escribir(dato: &Dato, salida: &mut Vec<u8>) {
    let mut cabecera = |letra: u8, largo: usize| {
        salida.push(letra);
        let largo = u32::try_from(largo).expect("más de 4 GB en un mensaje");
        salida.extend(largo.to_be_bytes());
    };
    match dato {
        Dato::Texto(t) => {
            cabecera(b't', t.len());
            salida.extend(t.as_bytes());
        }
        Dato::Lista(l) => {
            cabecera(b'l', l.len());
            for d in l {
                escribir(d, salida);
            }
        }
        Dato::Numero(n) => {
            salida.push(b'n');
            salida.extend(n.to_be_bytes());
        }
    }
}
