//! Firmar un archivo: cualquiera puede comprobar quién lo hizo, y nadie imitarlo.
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

/// Va delante de lo firmado. Así una firma de este programa no sirve en otro.
const PARA: &[u8] = b"cofre: archivo v1\0";

fn con_contexto(datos: &[u8]) -> Vec<u8> {
    [PARA, datos].concat()
}

pub fn nueva_clave() -> std::io::Result<SigningKey> {
    Ok(SigningKey::from_bytes(&crate::al_azar()?))
}

pub fn firmar(clave: &SigningKey, datos: &[u8]) -> [u8; 64] {
    clave.sign(&con_contexto(datos)).to_bytes()
}

pub fn es_suya(publica: &[u8; 32], datos: &[u8], firma: &[u8; 64]) -> bool {
    let Ok(publica) = VerifyingKey::from_bytes(publica) else {
        return false;
    };
    // La versión estricta rechaza claves y firmas con más de una lectura.
    publica
        .verify_strict(&con_contexto(datos), &Signature::from_bytes(firma))
        .is_ok()
}
