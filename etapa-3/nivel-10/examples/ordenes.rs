use bytes::{Buf, BufMut, Bytes, BytesMut};

#[derive(Debug, PartialEq)]
enum Orden {
    Guardar { clave: String, valor: Bytes },
    Leer { clave: String },
}

#[derive(Debug, PartialEq)]
enum Fallo {
    Corto,
    Desconocida(u8),
    ClaveIlegible,
    Sobra(usize),
}

impl Orden {
    fn escribir(&self, salida: &mut BytesMut) {
        let (codigo, clave) = match self {
            Self::Guardar { clave, .. } => (1, clave),
            Self::Leer { clave } => (2, clave),
        };
        salida.put_u8(codigo);
        // Quien construye la orden garantiza claves de menos de 64 KiB.
        salida.put_u16(clave.len() as u16);
        salida.put_slice(clave.as_bytes());
        if let Self::Guardar { valor, .. } = self {
            salida.put_slice(valor);
        }
    }

    fn leer(mut mensaje: Bytes) -> Result<Self, Fallo> {
        let codigo = mensaje.try_get_u8().map_err(|_| Fallo::Corto)?;
        let largo = mensaje.try_get_u16().map_err(|_| Fallo::Corto)?.into();
        if mensaje.remaining() < largo {
            return Err(Fallo::Corto);
        }
        let clave = mensaje.split_to(largo);
        let clave = str::from_utf8(&clave)
            .map_err(|_| Fallo::ClaveIlegible)?
            .to_string();
        match codigo {
            1 => Ok(Self::Guardar {
                clave,
                valor: mensaje,
            }),
            2 if mensaje.is_empty() => Ok(Self::Leer { clave }),
            2 => Err(Fallo::Sobra(mensaje.len())),
            otro => Err(Fallo::Desconocida(otro)),
        }
    }
}

fn main() {
    let orden = Orden::Guardar {
        clave: "color".into(),
        valor: Bytes::from_static(b"rojo"),
    };
    let mut salida = BytesMut::new();
    orden.escribir(&mut salida);
    println!("{:02X?}", &salida[..]);
    assert_eq!(Orden::leer(salida.freeze()), Ok(orden));

    println!("{:?}", Orden::leer(Bytes::from_static(&[9, 0, 0])));
    println!("{:?}", Orden::leer(Bytes::from_static(&[2, 0, 200, b'x'])));
}
