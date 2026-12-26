//! CRC-32: un resumen de 4 bytes que delata datos estropeados.

const TABLA: [u32; 256] = {
    let mut tabla = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut bit = 0;
        while bit < 8 {
            c = if c & 1 == 1 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            bit += 1;
        }
        tabla[i] = c;
        i += 1;
    }
    tabla
};

/// Calcula el CRC-32 de unos bytes.
pub fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0, |c, &b| {
        TABLA[((c ^ u32::from(b)) & 0xFF) as usize] ^ (c >> 8)
    })
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn valor_conocido() {
        // Valor publicado con la definición del algoritmo.
        assert_eq!(super::crc32(b"123456789"), 0xCBF4_3926);
    }
}
