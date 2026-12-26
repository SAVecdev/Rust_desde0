//! Archivos cifrados con contraseña y archivos firmados.
//!
//! No inventa ningún cifrado: junta piezas revisadas por especialistas. Lo que
//! hay que decidir aquí es cómo se juntan, que también es donde se falla.
pub mod cerrado;
pub mod firma;

/// Bytes imprevisibles, pedidos al sistema operativo.
pub fn al_azar<const N: usize>() -> std::io::Result<[u8; N]> {
    let mut b = [0; N];
    getrandom::fill(&mut b).map_err(std::io::Error::other)?;
    Ok(b)
}
