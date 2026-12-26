use almacen::arbol::Arbol;
use almacen::cache::Cache;
use std::io::{self, Cursor};

fn main() -> io::Result<()> {
    let cache = Cache::abrir(Cursor::new(Vec::new()), 50)?;
    let mut a = Arbol::con_maximo(cache, 4)?;
    for clave in [50, 20, 80, 10, 30, 60, 90, 70, 40, 25, 35] {
        a.insertar(clave, clave * 100)?;
        if [10, 30, 35].contains(&clave) {
            println!("con el {clave}:\n{}", a.dibujo()?);
        }
    }
    println!("{:?} {:?}", a.buscar(35)?, a.buscar(36)?);
    println!("{:?}", a.rango(26, 60)?);
    Ok(())
}
