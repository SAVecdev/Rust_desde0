use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

/// Suma FNV-1a. Detecta daños accidentales, no engaños.
fn suma(datos: &[u8]) -> u32 {
    datos.iter().fold(0x811c_9dc5, |s, b| {
        (s ^ u32::from(*b)).wrapping_mul(0x0100_0193)
    })
}

/// Separa el primer registro completo y correcto.
fn separar(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let (largo, resto) = bytes.split_first_chunk::<4>()?;
    let (esperada, resto) = resto.split_first_chunk::<4>()?;
    let (contenido, resto) = resto.split_at_checked(u32::from_le_bytes(*largo) as usize)?;
    (suma(contenido) == u32::from_le_bytes(*esperada)).then_some((contenido, resto))
}

struct Diario {
    archivo: File,
}

impl Diario {
    /// Abre el diario, recupera los registros enteros y descarta el resto.
    fn abrir(ruta: &Path) -> io::Result<(Self, Vec<Vec<u8>>)> {
        let mut archivo = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(ruta)?;
        archivo.try_lock()?; // un solo programa a la vez
        let mut bytes = Vec::new();
        archivo.read_to_end(&mut bytes)?;

        let mut registros = Vec::new();
        let mut resto = &bytes[..];
        while let Some((contenido, siguiente)) = separar(resto) {
            registros.push(contenido.to_vec());
            resto = siguiente;
        }
        let bueno = (bytes.len() - resto.len()) as u64;
        archivo.set_len(bueno)?;
        archivo.seek(SeekFrom::Start(bueno))?;
        Ok((Self { archivo }, registros))
    }

    /// Cuando devuelve `Ok`, el registro está en el disco.
    fn anotar(&mut self, contenido: &[u8]) -> io::Result<()> {
        let largo = u32::try_from(contenido.len()).map_err(io::Error::other)?;
        let mut todo = Vec::with_capacity(8 + contenido.len());
        todo.extend(largo.to_le_bytes());
        todo.extend(suma(contenido).to_le_bytes());
        todo.extend(contenido);
        self.archivo.write_all(&todo)?;
        self.archivo.sync_data()
    }
}

fn main() -> io::Result<()> {
    let ruta = std::env::temp_dir().join(format!("diario-{}.dat", std::process::id()));
    let (mut d, _) = Diario::abrir(&ruta)?;
    for linea in ["pan 120", "leche 95", "queso 610"] {
        d.anotar(linea.as_bytes())?;
    }
    drop(d);
    let entero = std::fs::read(&ruta)?;

    // Simula un corte después de cada byte posible.
    let mut recuperados = [0; 4];
    for corte in 0..=entero.len() {
        std::fs::write(&ruta, &entero[..corte])?;
        let (mut d, registros) = Diario::abrir(&ruta)?;
        d.anotar(b"nuevo")?;
        drop(d);
        let (_, despues) = Diario::abrir(&ruta)?;
        assert_eq!(despues.len(), registros.len() + 1);
        recuperados[registros.len()] += 1;
    }
    println!(
        "{} bytes, registros recuperados según el corte: {recuperados:?}",
        entero.len()
    );
    std::fs::remove_file(ruta)
}
