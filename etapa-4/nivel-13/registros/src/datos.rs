use crate::Resumen;
use std::fmt::Write as _;
use std::io::{self, Write};

/// Inventa un registro. Con la misma semilla sale siempre el mismo.
///
/// Unas pocas rutas reciben casi todas las peticiones, como en la realidad.
pub fn generar(lineas: usize, semilla: u64) -> String {
    let mut estado = semilla | 1;
    let mut azar = |tope: u64| {
        // xorshift64*: rápido y de sobra para inventar datos.
        estado ^= estado >> 12;
        estado ^= estado << 25;
        estado ^= estado >> 27;
        (estado.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) % tope
    };
    let mut texto = String::with_capacity(lineas * 34);
    for _ in 0..lineas {
        let metodo = ["GET", "GET", "GET", "POST", "DELETE"][azar(5) as usize];
        let seccion = ["libros", "socios", "prestamos", "buscar"][azar(4) as usize];
        let numero = azar(40) * azar(40);
        let codigo = [200, 200, 200, 200, 201, 304, 404, 500][azar(8) as usize];
        let (bytes, micros) = (azar(20_000), 80 + azar(900) * azar(30));
        writeln!(
            texto,
            "{metodo} /{seccion}/{numero} {codigo} {bytes} {micros}"
        )
        .expect("escribir en un String no falla");
    }
    texto
}

/// Escribe las `cuantas` rutas con más peticiones.
pub fn escribir_informe(
    resumen: &Resumen,
    cuantas: usize,
    salida: &mut impl Write,
) -> io::Result<()> {
    let mut rutas: Vec<_> = resumen.rutas.iter().collect();
    rutas.sort_by_key(|(nombre, r)| (std::cmp::Reverse(r.peticiones), *nombre));
    writeln!(
        salida,
        "{:<20} {:>9} {:>7} {:>9}",
        "ruta", "veces", "errores", "peor ms"
    )?;
    for (nombre, r) in rutas.into_iter().take(cuantas) {
        writeln!(
            salida,
            "{nombre:<20} {:>9} {:>7} {:>9.1}",
            r.peticiones,
            r.errores,
            f64::from(r.maximo) / 1000.0
        )?;
    }
    writeln!(
        salida,
        "{} rutas, {} líneas ilegibles",
        resumen.rutas.len(),
        resumen.ilegibles
    )
}
