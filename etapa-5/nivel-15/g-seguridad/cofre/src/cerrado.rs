//! El formato cifrado.
//!
//! ```text
//! COFRE1 | memoria u32 | vueltas u32 | sal [16] | prefijo [19]    cabecera
//! trozo de 64 KiB cifrado + sello [16]                            las veces que haga falta
//! último trozo, quizá más corto + sello [16]
//! ```
//! La cabecera no es secreta, pero va sellada con cada trozo.
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use std::fmt;
use std::io::{self, Read, Write};
use zeroize::Zeroizing;

const MARCA: &[u8; 6] = b"COFRE1";
const TROZO: usize = 64 * 1024;
const SELLO: usize = 16;
const CABECERA: usize = 6 + 4 + 4 + 16 + 19;

/// Cuánto cuesta probar una contraseña. Es caro a propósito.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coste {
    pub memoria_kib: u32,
    pub vueltas: u32,
}

impl Default for Coste {
    fn default() -> Self {
        Coste {
            memoria_kib: 64 * 1024,
            vueltas: 3,
        }
    }
}

impl Coste {
    /// Lo que aceptamos leer de un archivo ajeno: ni ridículo ni un ataque.
    fn razonable(self) -> bool {
        (8 * 1024..=1024 * 1024).contains(&self.memoria_kib) && (1..=20).contains(&self.vueltas)
    }
}

#[derive(Debug)]
pub enum Fallo {
    /// La contraseña no es esa, o alguien ha tocado el archivo. No se distingue.
    NoAbre,
    NoEsUnCofre,
    CosteAbsurdo,
    Archivo(io::Error),
}

impl fmt::Display for Fallo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Fallo::NoAbre => f.write_str("contraseña equivocada o archivo alterado"),
            Fallo::NoEsUnCofre => f.write_str("no es un archivo cofre"),
            Fallo::CosteAbsurdo => f.write_str("el archivo pide un coste fuera de lo razonable"),
            Fallo::Archivo(e) => write!(f, "{e}"),
        }
    }
}
impl std::error::Error for Fallo {}
impl From<io::Error> for Fallo {
    fn from(e: io::Error) -> Self {
        Fallo::Archivo(e)
    }
}

/// Convierte una contraseña en una clave de 32 bytes, despacio.
fn clave(contrasena: &str, sal: &[u8], coste: Coste) -> Result<Zeroizing<[u8; 32]>, Fallo> {
    let ajustes = Params::new(coste.memoria_kib, coste.vueltas, 1, Some(32))
        .map_err(|_| Fallo::CosteAbsurdo)?;
    let mut clave = Zeroizing::new([0; 32]); // se borra sola al soltarla
    Argon2::new(Algorithm::Argon2id, Version::V0x13, ajustes)
        .hash_password_into(contrasena.as_bytes(), sal, &mut *clave)
        .map_err(|_| Fallo::CosteAbsurdo)?;
    Ok(clave)
}

/// Un número distinto para cada trozo, con una marca en el último.
fn numero(prefijo: &[u8], trozo: u32, ultimo: bool) -> XNonce {
    let mut n = [0; 24];
    n[..19].copy_from_slice(prefijo);
    n[19..23].copy_from_slice(&trozo.to_be_bytes());
    n[23] = u8::from(ultimo);
    n.into()
}

pub fn cerrar(
    mut entrada: impl Read,
    mut salida: impl Write,
    contrasena: &str,
    coste: Coste,
) -> Result<(), Fallo> {
    let mut cabecera = Vec::with_capacity(CABECERA);
    cabecera.extend(MARCA);
    cabecera.extend(coste.memoria_kib.to_be_bytes());
    cabecera.extend(coste.vueltas.to_be_bytes());
    cabecera.extend(crate::al_azar::<16>()?);
    cabecera.extend(crate::al_azar::<19>()?);
    salida.write_all(&cabecera)?;

    let (sal, prefijo) = cabecera[14..].split_at(16);
    let cifrador = XChaCha20Poly1305::new((&*clave(contrasena, sal, coste)?).into());
    por_trozos(&mut entrada, TROZO, |i, ultimo, trozo| {
        let carga = Payload {
            msg: trozo,
            aad: &cabecera,
        };
        let cifrado = cifrador
            .encrypt(&numero(prefijo, i, ultimo), carga)
            .map_err(|_| Fallo::NoAbre)?;
        Ok(salida.write_all(&cifrado)?)
    })
}

/// Escribe en `salida` solo trozos comprobados. Si devuelve un error, lo
/// escrito es auténtico pero está incompleto: quien llama debe descartarlo.
pub fn abrir(
    mut entrada: impl Read,
    mut salida: impl Write,
    contrasena: &str,
) -> Result<(), Fallo> {
    let mut cabecera = [0; CABECERA];
    entrada
        .read_exact(&mut cabecera)
        .map_err(|_| Fallo::NoEsUnCofre)?;
    if !cabecera.starts_with(MARCA) {
        return Err(Fallo::NoEsUnCofre);
    }
    let u32_en = |i: usize| u32::from_be_bytes(std::array::from_fn(|k| cabecera[i + k]));
    let coste = Coste {
        memoria_kib: u32_en(6),
        vueltas: u32_en(10),
    };
    // Antes de gastar un solo byte: estos números los ha escrito cualquiera.
    if !coste.razonable() {
        return Err(Fallo::CosteAbsurdo);
    }
    let (sal, prefijo) = cabecera[14..].split_at(16);
    let cifrador = XChaCha20Poly1305::new((&*clave(contrasena, sal, coste)?).into());
    por_trozos(&mut entrada, TROZO + SELLO, |i, ultimo, trozo| {
        let carga = Payload {
            msg: trozo,
            aad: &cabecera,
        };
        let claro = cifrador
            .decrypt(&numero(prefijo, i, ultimo), carga)
            .map_err(|_| Fallo::NoAbre)?;
        Ok(salida.write_all(&Zeroizing::new(claro))?)
    })
}

/// Reparte la entrada en trozos y avisa de cuál es el último. Siempre hay uno.
fn por_trozos(
    entrada: &mut impl Read,
    medida: usize,
    mut con: impl FnMut(u32, bool, &[u8]) -> Result<(), Fallo>,
) -> Result<(), Fallo> {
    let mut leer = || -> io::Result<Zeroizing<Vec<u8>>> {
        let mut b = Zeroizing::new(Vec::with_capacity(medida));
        entrada.by_ref().take(medida as u64).read_to_end(&mut b)?;
        Ok(b)
    };
    let mut actual = leer()?;
    for i in 0..u32::MAX {
        let siguiente = leer()?;
        let ultimo = siguiente.is_empty();
        con(i, ultimo, &actual)?;
        if ultimo {
            return Ok(());
        }
        actual = siguiente;
    }
    Err(io::Error::other("archivo demasiado grande").into())
}
