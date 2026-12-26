use std::env;
use std::error::Error;
use std::fmt::Write;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    // Sin estas líneas, Cargo repetiría todo al cambiar cualquier archivo.
    println!("cargo::rerun-if-changed=c/medidas.c");
    println!("cargo::rerun-if-changed=c/medidas.h");
    println!("cargo::rerun-if-changed=unidades.txt");

    cc::Build::new().file("c/medidas.c").compile("medidas");

    let mut codigo = String::from("pub const UNIDADES: &[(&str, f64)] = &[\n");
    for (i, linea) in fs::read_to_string("unidades.txt")?.lines().enumerate() {
        let (nombre, metros) = linea
            .split_once('=')
            .ok_or_else(|| format!("unidades.txt:{}: falta el signo =", i + 1))?;
        let metros: f64 = metros.trim().parse()?;
        writeln!(codigo, "    ({:?}, {metros:?}),", nombre.trim())?;
    }
    codigo.push_str("];\n");
    let destino = PathBuf::from(env::var("OUT_DIR")?).join("unidades.rs");
    fs::write(destino, codigo)?;
    Ok(())
}
