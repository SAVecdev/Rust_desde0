use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Lista los archivos de una carpeta y sus subcarpetas con esa extensión.
///
/// Se salta `target` y todo lo que empiece por punto. No sigue los enlaces.
/// El orden es siempre el mismo.
///
/// # Errors
///
/// Falla si no puede leer alguna de las carpetas.
pub fn listar(raiz: &Path, extension: &str) -> io::Result<Vec<PathBuf>> {
    let mut encontrados = Vec::new();
    let mut pendientes = vec![raiz.to_path_buf()];
    while let Some(carpeta) = pendientes.pop() {
        for entrada in fs::read_dir(&carpeta)? {
            let entrada = entrada?;
            let nombre = entrada.file_name();
            if nombre == "target" || nombre.to_string_lossy().starts_with('.') {
                continue;
            }
            let tipo = entrada.file_type()?;
            let ruta = entrada.path();
            if tipo.is_dir() {
                pendientes.push(ruta);
            } else if tipo.is_file() && ruta.extension().is_some_and(|e| e == extension) {
                encontrados.push(ruta);
            }
        }
    }
    encontrados.sort();
    Ok(encontrados)
}
