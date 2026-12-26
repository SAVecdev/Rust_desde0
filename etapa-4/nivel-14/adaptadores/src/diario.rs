use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

/// Un archivo de líneas al que solo se añade.
///
/// Una línea sin su salto final es una escritura cortada a medias, y se
/// descarta al abrir.
#[derive(Debug)]
pub struct Diario {
    archivo: File,
    /// Una escritura falló y no sabemos qué quedó en el archivo.
    dudoso: bool,
}

impl Diario {
    /// Abre el diario y devuelve las líneas que ya tenía.
    pub fn abrir(ruta: &Path) -> io::Result<(Self, Vec<String>)> {
        let mut archivo = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(ruta)?;
        archivo.try_lock()?;
        let mut bytes = Vec::new();
        archivo.read_to_end(&mut bytes)?;
        let bueno = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
        bytes.truncate(bueno);
        archivo.set_len(bueno as u64)?;
        archivo.seek(SeekFrom::Start(bueno as u64))?;
        let texto = String::from_utf8(bytes).map_err(io::Error::other)?;
        let diario = Self {
            archivo,
            dudoso: false,
        };
        Ok((diario, texto.lines().map(String::from).collect()))
    }

    /// Al devolver `Ok`, la línea está en el disco.
    ///
    /// Tras un error se niega a escribir más, para no añadir detrás de una
    /// línea a medias. Al abrirlo de nuevo se recupera.
    pub fn anadir(&mut self, linea: &str) -> io::Result<()> {
        debug_assert!(!linea.contains('\n'));
        if self.dudoso {
            return Err(io::Error::other("falló una escritura anterior"));
        }
        self.dudoso = true;
        self.archivo.write_all(format!("{linea}\n").as_bytes())?;
        self.archivo.sync_data()?;
        self.dudoso = false;
        Ok(())
    }
}
