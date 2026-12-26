use almacen::cache::Cache;
use std::io::{self, Cursor};

fn probar(capacidad: usize) -> io::Result<()> {
    let mut c = Cache::abrir(Cursor::new(Vec::new()), capacidad)?;
    for _ in 0..100 {
        c.nueva()?;
    }
    c.guardar()?;
    c.cuentas = Default::default();
    // Nueve de cada diez visitas van a diez páginas famosas.
    let mut n = 1_u32;
    for i in 0..10_000 {
        n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let azar = n >> 16;
        let pagina = if i % 10 == 0 { azar % 100 } else { azar % 10 };
        c.ver(pagina)?;
    }
    let k = c.cuentas;
    println!(
        "{capacidad:>3} marcos: {:>5} aciertos, {:>5} lecturas",
        k.aciertos, k.lecturas
    );
    Ok(())
}

fn main() -> io::Result<()> {
    [1, 5, 10, 15, 30, 100].into_iter().try_for_each(probar)
}
