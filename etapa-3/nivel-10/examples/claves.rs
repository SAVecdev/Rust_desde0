use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{Error, PasswordHasher, PasswordVerifier};
use sha2::{Digest, Sha256};
use std::time::Instant;

fn main() -> Result<(), Error> {
    let clave = b"mar-tortilla-lunes-73";

    let una = Argon2::default().hash_password(clave)?.to_string();
    let otra = Argon2::default().hash_password(clave)?.to_string();
    println!("principio: {}…", &una[..30]);
    println!("la misma clave da la misma huella: {}", una == otra);

    let guardada = PasswordHash::new(&una)?;
    let vale = |c: &[u8]| Argon2::default().verify_password(c, &guardada).is_ok();
    println!("la buena: {}, la mala: {}", vale(clave), vale(b"1234"));

    let reloj = Instant::now();
    for _ in 0..5 {
        Argon2::default().hash_password(clave)?;
    }
    let lenta = reloj.elapsed() / 5;
    let reloj = Instant::now();
    for i in 0..100_000_u32 {
        std::hint::black_box(Sha256::digest(i.to_le_bytes()));
    }
    let rapida = reloj.elapsed() / 100_000;
    let veces = lenta.as_nanos() / rapida.as_nanos().max(1);
    println!(
        "Argon2 cuesta más de 1000 veces lo que SHA-256: {}",
        veces > 1000
    );
    Ok(())
}
