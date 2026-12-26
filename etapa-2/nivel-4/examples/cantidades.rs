use std::num::ParseIntError;

fn leer_par(linea: &str) -> Result<(u32, u32), ParseIntError> {
    let (a, b) = linea.split_once('x').unwrap_or((linea, "1"));
    let a = a.trim().parse::<u32>()?;
    let b = b.trim().parse::<u32>()?;
    Ok((a, b))
}

fn main() {
    for linea in ["3x4", " 5 x 6 ", "7", "tres x 4", "3x", "3x99999999999"] {
        match leer_par(linea) {
            Ok((a, b)) => println!("{linea:?}: {} unidades", a * b),
            Err(e) => println!("{linea:?}: {e}"),
        }
    }
}
