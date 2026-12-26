//! Tres funciones de Rust que se usan desde Python.
use numpy::{IntoPyArray, PyArray1, PyReadonlyArray1};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// Cuántas letras hay que cambiar, quitar o poner para ir de `a` a `b`.
#[pyfunction]
fn distancia(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut fila: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diagonal = fila[0];
        fila[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let cambiar = diagonal + usize::from(x != *y);
            diagonal = fila[j + 1];
            fila[j + 1] = cambiar.min(fila[j] + 1).min(diagonal + 1);
        }
    }
    fila[b.len()]
}

/// Media de cada grupo de `ancho` valores seguidos. No copia la entrada.
#[pyfunction]
fn media_movil<'py>(
    py: Python<'py>,
    datos: PyReadonlyArray1<'py, f64>,
    ancho: usize,
) -> PyResult<Bound<'py, PyArray1<f64>>> {
    // Falla si el array tiene saltos, por ejemplo `x[::2]`.
    let datos = datos.as_slice()?;
    if ancho == 0 || ancho > datos.len() {
        let queja = format!("ancho debe estar entre 1 y {}, y es {ancho}", datos.len());
        return Err(PyValueError::new_err(queja));
    }
    let mut suma: f64 = datos[..ancho].iter().sum();
    let mut salida = Vec::with_capacity(datos.len() - ancho + 1);
    salida.push(suma / ancho as f64);
    for (entra, sale) in datos[ancho..].iter().zip(datos) {
        suma += entra - sale;
        salida.push(suma / ancho as f64);
    }
    Ok(salida.into_pyarray(py)) // el Vec pasa a ser el array: tampoco se copia
}

/// Cuenta primos con todos los hilos que le digas, y deja a Python seguir.
#[pyfunction]
fn primos(py: Python<'_>, hasta: u64, hilos: u64) -> PyResult<u64> {
    if !(1..=256).contains(&hilos) {
        return Err(PyValueError::new_err("hilos debe estar entre 1 y 256"));
    }
    // Dentro de `detach` no se puede tocar nada de Python. El compilador lo vigila.
    Ok(py.detach(|| {
        std::thread::scope(|s| {
            let obreros: Vec<_> = (0..hilos)
                .map(|h| {
                    let suyos = (2..hasta).skip(h as usize).step_by(hilos as usize);
                    s.spawn(move || suyos.filter(|n| es_primo(*n)).count() as u64)
                })
                .collect();
            obreros.into_iter().map(|o| o.join().unwrap_or(0)).sum()
        })
    }))
}

fn es_primo(n: u64) -> bool {
    (2..)
        .take_while(|d| d * d <= n)
        .all(|d| !n.is_multiple_of(d))
}

/// El nombre de esta función es el del módulo en Python.
#[pymodule]
fn veloz(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(distancia, m)?)?;
    m.add_function(wrap_pyfunction!(media_movil, m)?)?;
    m.add_function(wrap_pyfunction!(primos, m)?)?;
    Ok(())
}
