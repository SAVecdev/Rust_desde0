use std::io::{Cursor, Read, Seek, SeekFrom, Write};

/// Añade un registro al final y devuelve la posición donde empieza.
fn guardar<A: Write + Seek>(archivo: &mut A, registro: &[u8]) -> std::io::Result<u64> {
    let posicion = archivo.seek(SeekFrom::End(0))?;
    archivo.write_all(&(registro.len() as u32).to_le_bytes())?;
    archivo.write_all(registro)?;
    Ok(posicion)
}

/// Va directamente a una posición y lee solo ese registro.
fn leer<A: Read + Seek>(archivo: &mut A, posicion: u64) -> std::io::Result<Vec<u8>> {
    archivo.seek(SeekFrom::Start(posicion))?;
    let mut largo = [0; 4];
    archivo.read_exact(&mut largo)?;
    let mut registro = vec![0; u32::from_le_bytes(largo) as usize];
    archivo.read_exact(&mut registro)?;
    Ok(registro)
}

fn main() -> std::io::Result<()> {
    let mut archivo = Cursor::new(Vec::new());
    let mut posiciones = Vec::new();
    for nombre in ["Ana", "Bernardo", "Carla"] {
        posiciones.push(guardar(&mut archivo, nombre.as_bytes())?);
    }
    println!("posiciones: {posiciones:?}");
    let bernardo = leer(&mut archivo, posiciones[1])?;
    println!("{}", String::from_utf8_lossy(&bernardo));
    println!("{:?}", &archivo.get_ref()[..12]);
    Ok(())
}
