//! Aprendizaje automático sin bibliotecas: lo justo para ver qué ocurre dentro.
pub mod cinta;
pub mod lineal;

/// Error medio, en las mismas unidades que los datos.
pub fn error_medio(predicho: &[f64], real: &[f64]) -> f64 {
    assert_eq!(predicho.len(), real.len());
    let suma: f64 = predicho.iter().zip(real).map(|(p, r)| (p - r).abs()).sum();
    suma / real.len().max(1) as f64
}
