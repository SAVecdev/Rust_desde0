//! Lo que la base necesita del disco, y dos discos: el de verdad y uno que se apaga.

use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Operaciones mínimas sobre una carpeta de archivos.
pub trait Disco {
    fn lista(&self) -> io::Result<Vec<String>>;
    fn leer(&self, nombre: &str) -> io::Result<Vec<u8>>;
    fn leer_trozo(&self, nombre: &str, desde: u64, largo: usize) -> io::Result<Vec<u8>>;
    /// Escribe al final. Puede perderse en un corte hasta llamar a `sincronizar`.
    fn anadir(&mut self, nombre: &str, bytes: &[u8]) -> io::Result<()>;
    /// Al volver con `Ok`, lo escrito en el archivo sobrevive a un corte.
    fn sincronizar(&mut self, nombre: &str) -> io::Result<()>;
    /// Deja el archivo en `largo` bytes.
    fn recortar(&mut self, nombre: &str, largo: u64) -> io::Result<()>;
    /// Cambia el contenido entero: tras un corte está el viejo o el nuevo, nunca una mezcla.
    fn reemplazar(&mut self, nombre: &str, bytes: &[u8]) -> io::Result<()>;
    fn borrar(&mut self, nombre: &str) -> io::Result<()>;
}

/// Una carpeta del equipo.
pub struct DiscoReal {
    carpeta: PathBuf,
    abiertos: HashMap<String, File>,
}

impl DiscoReal {
    pub fn abrir(carpeta: impl AsRef<Path>) -> io::Result<Self> {
        fs::create_dir_all(&carpeta)?;
        Ok(Self {
            carpeta: carpeta.as_ref().to_path_buf(),
            abiertos: HashMap::new(),
        })
    }

    fn sincronizar_carpeta(&self) -> io::Result<()> {
        // En Linux y macOS, el nombre de un archivo nuevo vive en la carpeta y
        // también hay que guardarlo. Windows no permite abrirla de este modo.
        #[cfg(unix)]
        File::open(&self.carpeta)?.sync_all()?;
        Ok(())
    }

    fn archivo(&mut self, nombre: &str) -> io::Result<&mut File> {
        if !self.abiertos.contains_key(nombre) {
            let ruta = self.carpeta.join(nombre);
            let nuevo = !ruta.exists();
            let archivo = OpenOptions::new().append(true).create(true).open(ruta)?;
            if nuevo {
                self.sincronizar_carpeta()?;
            }
            self.abiertos.insert(nombre.to_string(), archivo);
        }
        self.abiertos
            .get_mut(nombre)
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }
}

impl Disco for DiscoReal {
    fn lista(&self) -> io::Result<Vec<String>> {
        fs::read_dir(&self.carpeta)?
            .map(|e| Ok(e?.file_name().to_string_lossy().into_owned()))
            .collect()
    }

    fn leer(&self, nombre: &str) -> io::Result<Vec<u8>> {
        fs::read(self.carpeta.join(nombre))
    }

    fn leer_trozo(&self, nombre: &str, desde: u64, largo: usize) -> io::Result<Vec<u8>> {
        let mut archivo = File::open(self.carpeta.join(nombre))?;
        archivo.seek(SeekFrom::Start(desde))?;
        let mut bytes = vec![0; largo];
        archivo.read_exact(&mut bytes)?;
        Ok(bytes)
    }

    fn anadir(&mut self, nombre: &str, bytes: &[u8]) -> io::Result<()> {
        self.archivo(nombre)?.write_all(bytes)
    }

    fn sincronizar(&mut self, nombre: &str) -> io::Result<()> {
        self.archivo(nombre)?.sync_all()
    }

    fn recortar(&mut self, nombre: &str, largo: u64) -> io::Result<()> {
        self.abiertos.remove(nombre);
        let archivo = OpenOptions::new()
            .write(true)
            .open(self.carpeta.join(nombre))?;
        archivo.set_len(largo)?;
        archivo.sync_all()
    }

    fn reemplazar(&mut self, nombre: &str, bytes: &[u8]) -> io::Result<()> {
        let provisional = self.carpeta.join(format!("{nombre}.nuevo"));
        let mut archivo = File::create(&provisional)?;
        archivo.write_all(bytes)?;
        archivo.sync_all()?;
        drop(archivo);
        fs::rename(provisional, self.carpeta.join(nombre))?;
        self.sincronizar_carpeta()
    }

    fn borrar(&mut self, nombre: &str) -> io::Result<()> {
        self.abiertos.remove(nombre);
        fs::remove_file(self.carpeta.join(nombre))
    }
}

#[derive(Default)]
struct Archivo {
    bytes: Vec<u8>,
    /// Cuántos bytes sobrevivirían a un corte ahora mismo.
    a_salvo: usize,
}

#[derive(Default)]
struct Estado {
    archivos: BTreeMap<String, Archivo>,
    operaciones: usize,
    corte: Option<usize>,
    apagado: bool,
}

/// Un disco en memoria al que se le puede cortar la luz en una operación concreta.
#[derive(Clone, Default)]
pub struct DiscoDePrueba(Arc<Mutex<Estado>>);

impl DiscoDePrueba {
    pub fn nuevo() -> Self {
        Self::default()
    }

    fn estado(&self) -> MutexGuard<'_, Estado> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// La operación número `n` a partir de ahora se quedará a medias.
    pub fn cortar_en(&self, n: usize) {
        let mut e = self.estado();
        e.corte = Some(e.operaciones + n);
    }

    pub fn operaciones(&self) -> usize {
        self.estado().operaciones
    }

    /// Vuelve la luz. De lo que no estaba a salvo queda solo la fracción `parte` de 4.
    pub fn encender(&self, parte: usize) {
        let mut e = self.estado();
        (e.apagado, e.corte) = (false, None);
        for a in e.archivos.values_mut() {
            let queda = a.a_salvo + (a.bytes.len() - a.a_salvo) * parte.min(4) / 4;
            a.bytes.truncate(queda);
            a.a_salvo = queda;
        }
    }

    /// Estropea un byte, como haría un disco viejo.
    pub fn estropear(&self, nombre: &str, posicion: usize) {
        if let Some(b) = self
            .estado()
            .archivos
            .get_mut(nombre)
            .and_then(|a| a.bytes.get_mut(posicion))
        {
            *b ^= 0x40;
        }
    }

    /// Cuenta una operación que modifica. Devuelve `true` si es la del corte.
    fn paso(e: &mut Estado) -> io::Result<bool> {
        if e.apagado {
            return Err(io::Error::other("sin luz"));
        }
        e.operaciones += 1;
        e.apagado = e.corte.is_some_and(|c| e.operaciones >= c);
        Ok(e.apagado)
    }
}

impl Disco for DiscoDePrueba {
    fn lista(&self) -> io::Result<Vec<String>> {
        Ok(self.estado().archivos.keys().cloned().collect())
    }

    fn leer(&self, nombre: &str) -> io::Result<Vec<u8>> {
        self.estado()
            .archivos
            .get(nombre)
            .map(|a| a.bytes.clone())
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }

    fn leer_trozo(&self, nombre: &str, desde: u64, largo: usize) -> io::Result<Vec<u8>> {
        let e = self.estado();
        let a = e.archivos.get(nombre).ok_or(io::ErrorKind::NotFound)?;
        let desde = desde as usize;
        a.bytes
            .get(desde..desde + largo)
            .map(<[u8]>::to_vec)
            .ok_or_else(|| io::ErrorKind::UnexpectedEof.into())
    }

    fn anadir(&mut self, nombre: &str, bytes: &[u8]) -> io::Result<()> {
        let mut e = self.estado();
        let corte = Self::paso(&mut e)?;
        let hasta = if corte { bytes.len() / 2 } else { bytes.len() };
        e.archivos
            .entry(nombre.to_string())
            .or_default()
            .bytes
            .extend(&bytes[..hasta]);
        if corte {
            Err(io::Error::other("corte de luz"))
        } else {
            Ok(())
        }
    }

    fn sincronizar(&mut self, nombre: &str) -> io::Result<()> {
        let mut e = self.estado();
        if Self::paso(&mut e)? {
            return Err(io::Error::other("corte de luz"));
        }
        if let Some(a) = e.archivos.get_mut(nombre) {
            a.a_salvo = a.bytes.len();
        }
        Ok(())
    }

    fn recortar(&mut self, nombre: &str, largo: u64) -> io::Result<()> {
        let mut e = self.estado();
        if Self::paso(&mut e)? {
            return Err(io::Error::other("corte de luz"));
        }
        if let Some(a) = e.archivos.get_mut(nombre) {
            a.bytes.truncate(largo as usize);
            a.a_salvo = a.bytes.len();
        }
        Ok(())
    }

    fn reemplazar(&mut self, nombre: &str, bytes: &[u8]) -> io::Result<()> {
        let mut e = self.estado();
        if Self::paso(&mut e)? {
            return Err(io::Error::other("corte de luz"));
        }
        e.archivos.insert(
            nombre.to_string(),
            Archivo {
                bytes: bytes.to_vec(),
                a_salvo: bytes.len(),
            },
        );
        Ok(())
    }

    fn borrar(&mut self, nombre: &str) -> io::Result<()> {
        let mut e = self.estado();
        if Self::paso(&mut e)? {
            return Err(io::Error::other("corte de luz"));
        }
        e.archivos.remove(nombre);
        Ok(())
    }
}
