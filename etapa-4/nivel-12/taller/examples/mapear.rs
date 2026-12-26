use memmap2::Mmap;
use std::fs::File;
use std::io::{self, BufWriter, Write};

fn main() -> io::Result<()> {
    let ruta = std::env::temp_dir().join(format!("mapa-{}.txt", std::process::id()));
    let mut f = BufWriter::new(File::create(&ruta)?);
    for i in 0..500_000 {
        writeln!(f, "registro número {i}")?;
    }
    f.into_inner()?.sync_all()?;

    let archivo = File::open(&ruta)?;
    // SAFETY: el archivo es temporal y nuestro. Nadie lo cambia ni lo acorta
    // mientras `mapa` está vivo.
    let mapa = unsafe { Mmap::map(&archivo)? };
    println!("{} MB a la vista", mapa.len() / 1_000_000);

    // `mapa` se usa como un `&[u8]` cualquiera.
    let mitad = mapa.len() / 2;
    let desde = mitad + mapa[mitad..].iter().position(|b| *b == b'\n').unwrap() + 1;
    let hasta = desde + mapa[desde..].iter().position(|b| *b == b'\n').unwrap();
    println!(
        "por la mitad: {}",
        String::from_utf8_lossy(&mapa[desde..hasta])
    );

    drop(mapa); // Windows no deja borrar un archivo mapeado
    std::fs::remove_file(ruta)
}
