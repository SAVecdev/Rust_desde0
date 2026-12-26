//! Transacciones con versiones, diario, tablas y recuperación.

use crate::diario;
use crate::disco::Disco;
use crate::suma::crc32;
use crate::tabla::{self, Lector, Registro, Tabla};
use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::fmt;
use std::io;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const MANIFIESTO: &str = "MANIFIESTO";

#[derive(Debug)]
pub enum ErrorBase {
    /// Otra transacción cambió esta clave después de nuestra foto. Se puede repetir.
    Conflicto(Vec<u8>),
    Disco(io::Error),
    /// Una escritura falló y ya no se sabe qué hay en el disco: hay que volver a abrir.
    Rota,
}

impl fmt::Display for ErrorBase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Conflicto(c) => write!(
                f,
                "otra transacción cambió antes «{}»",
                String::from_utf8_lossy(c)
            ),
            Self::Disco(e) => write!(f, "fallo del disco: {e}"),
            Self::Rota => write!(
                f,
                "la base quedó parada por un fallo anterior: vuelve a abrirla"
            ),
        }
    }
}

impl std::error::Error for ErrorBase {}

impl From<io::Error> for ErrorBase {
    fn from(e: io::Error) -> Self {
        Self::Disco(e)
    }
}

type Clave = Vec<u8>;
/// Lo que devuelve un recorrido: clave y valor.
pub type Pareja = (Vec<u8>, Vec<u8>);
type Valor = Option<Vec<u8>>;

struct Interior<D> {
    disco: D,
    /// Lo confirmado que aún no está en ninguna tabla.
    memoria: BTreeMap<(Clave, Reverse<u64>), Valor>,
    peso: usize,
    limite: usize,
    /// De la más nueva a la más vieja.
    tablas: Vec<Tabla>,
    diario: String,
    siguiente: u64,
    version: u64,
    /// Cuántas transacciones abiertas miran cada foto.
    fotos: BTreeMap<u64, usize>,
    rota: bool,
}

/// Una base de datos clave-valor. Clonarla da otra puerta a la misma base.
pub struct Base<D>(Arc<Mutex<Interior<D>>>);

impl<D> Clone for Base<D> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

/// Resumen del estado, para mirar por dentro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resumen {
    pub version: u64,
    pub en_memoria: usize,
    pub tablas: usize,
}

impl<D: Disco> Base<D> {
    /// Abre la base y recupera lo confirmado. `limite` son los bytes en memoria antes de volcar.
    pub fn abrir(disco: D, limite: usize) -> Result<Self, ErrorBase> {
        Ok(Self(Arc::new(Mutex::new(Interior::abrir(disco, limite)?))))
    }

    fn interior(&self) -> MutexGuard<'_, Interior<D>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Empieza una transacción que verá la base tal como está ahora.
    pub fn empezar(&self) -> Transaccion<D> {
        let mut i = self.interior();
        let foto = i.version;
        *i.fotos.entry(foto).or_default() += 1;
        drop(i);
        Transaccion {
            base: self.clone(),
            foto,
            cambios: BTreeMap::new(),
        }
    }

    /// Junta todas las tablas en una y tira las versiones que nadie puede ver.
    pub fn compactar(&self) -> Result<(), ErrorBase> {
        self.interior().compactar()
    }

    pub fn resumen(&self) -> Resumen {
        let i = self.interior();
        Resumen {
            version: i.version,
            en_memoria: i.memoria.len(),
            tablas: i.tablas.len(),
        }
    }
}

impl<D: Disco> Interior<D> {
    fn abrir(disco: D, limite: usize) -> Result<Self, ErrorBase> {
        let mut i = Self {
            disco,
            memoria: BTreeMap::new(),
            peso: 0,
            limite,
            tablas: Vec::new(),
            diario: String::new(),
            siguiente: 1,
            version: 0,
            fotos: BTreeMap::new(),
            rota: false,
        };
        match i.disco.leer(MANIFIESTO) {
            Ok(bytes) => i.leer_manifiesto(&bytes)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                i.diario = i.nombre_nuevo("diario");
                i.escribir_manifiesto()?;
            }
            Err(e) => return Err(e.into()),
        }
        i.repetir_diario()?;
        i.limpiar();
        Ok(i)
    }

    fn nombre_nuevo(&mut self, tipo: &str) -> String {
        let nombre = format!("{tipo}-{:06}", self.siguiente);
        self.siguiente += 1;
        nombre
    }

    /// Qué archivos forman la base. Todo lo que no esté aquí no existe.
    fn escribir_manifiesto(&mut self) -> io::Result<()> {
        let mut texto = format!(
            "siguiente {}\nversion {}\ndiario {}\n",
            self.siguiente, self.version, self.diario
        );
        for t in &self.tablas {
            texto += &format!("tabla {}\n", t.nombre);
        }
        texto += &format!("suma {}\n", crc32(texto.as_bytes()));
        self.disco.reemplazar(MANIFIESTO, texto.as_bytes())
    }

    fn leer_manifiesto(&mut self, bytes: &[u8]) -> io::Result<()> {
        let mal = || io::Error::new(io::ErrorKind::InvalidData, "manifiesto dañado");
        let texto = std::str::from_utf8(bytes).map_err(|_| mal())?;
        let corte = texto.rfind("suma ").ok_or_else(mal)?;
        let (cuerpo, suma) = texto.split_at(corte);
        if suma.trim_end() != format!("suma {}", crc32(cuerpo.as_bytes())) {
            return Err(mal());
        }
        for linea in cuerpo.lines() {
            let (campo, valor) = linea.split_once(' ').ok_or_else(mal)?;
            match campo {
                "siguiente" => self.siguiente = valor.parse().map_err(|_| mal())?,
                "version" => self.version = valor.parse().map_err(|_| mal())?,
                "diario" => self.diario = valor.to_string(),
                "tabla" => self.tablas.push(Tabla::abrir(&self.disco, valor)?),
                _ => return Err(mal()),
            }
        }
        Ok(())
    }

    /// Vuelve a aplicar lo confirmado que no llegó a una tabla.
    fn repetir_diario(&mut self) -> io::Result<()> {
        let bytes = match self.disco.leer(&self.diario) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e),
        };
        let lectura = diario::leer(&bytes);
        for apunte in &lectura.apuntes {
            let mut l = Lector(apunte);
            while !l.0.is_empty() {
                let r = Registro::leer(&mut l)?;
                self.version = self.version.max(r.version);
                self.recordar(r);
            }
        }
        if lectura.sobran > 0 {
            self.disco.recortar(&self.diario, lectura.buenos)?;
        }
        Ok(())
    }

    /// Borra restos de un volcado a medias. Si no puede, no pasa nada: se ignoran.
    fn limpiar(&mut self) {
        for nombre in self.disco.lista().unwrap_or_default() {
            let nuestro = nombre.starts_with("diario-") || nombre.starts_with("tabla-");
            let en_uso = nombre == self.diario || self.tablas.iter().any(|t| t.nombre == nombre);
            if nuestro && !en_uso {
                let _ = self.disco.borrar(&nombre);
            }
        }
    }

    fn recordar(&mut self, r: Registro) {
        self.peso += r.clave.len() + r.valor.as_ref().map_or(0, Vec::len) + 16;
        self.memoria.insert((r.clave, Reverse(r.version)), r.valor);
    }

    /// Lo último que se supo de `clave` en el momento `foto`.
    fn buscar(&self, clave: &[u8], foto: u64) -> io::Result<Option<(u64, Valor)>> {
        let desde = (clave.to_vec(), Reverse(foto));
        if let Some(((k, v), valor)) = self.memoria.range(desde..).next()
            && k == clave
        {
            return Ok(Some((v.0, valor.clone())));
        }
        for t in &self.tablas {
            if let Some(r) = t.buscar(&self.disco, clave, foto)? {
                return Ok(Some((r.version, r.valor)));
            }
        }
        Ok(None)
    }

    fn confirmar(&mut self, foto: u64, cambios: &BTreeMap<Clave, Valor>) -> Result<u64, ErrorBase> {
        if self.rota {
            return Err(ErrorBase::Rota);
        }
        for clave in cambios.keys() {
            if self.buscar(clave, u64::MAX)?.is_some_and(|(v, _)| v > foto) {
                return Err(ErrorBase::Conflicto(clave.clone()));
            }
        }
        let version = self.version + 1;
        let registros: Vec<Registro> = cambios
            .iter()
            .map(|(k, v)| Registro {
                clave: k.clone(),
                version,
                valor: v.clone(),
            })
            .collect();
        let mut apunte = Vec::new();
        for r in &registros {
            r.escribir(&mut apunte);
        }
        if let Err(e) = diario::apuntar(&mut self.disco, &self.diario, &apunte) {
            self.rota = true;
            return Err(e.into());
        }
        // Desde aquí la transacción está confirmada, pase lo que pase.
        self.version = version;
        for r in registros {
            self.recordar(r);
        }
        if self.peso > self.limite && self.volcar().is_err() {
            self.rota = true; // lo confirmado está en el diario: al abrir se recupera
        }
        Ok(version)
    }

    /// Pasa la memoria a una tabla nueva y empieza un diario vacío.
    fn volcar(&mut self) -> Result<(), ErrorBase> {
        let registros: Vec<Registro> = std::mem::take(&mut self.memoria)
            .into_iter()
            .map(|((clave, version), valor)| Registro {
                clave,
                version: version.0,
                valor,
            })
            .collect();
        self.peso = 0;
        let nueva = self.escribir_tabla(&registros)?;
        self.tablas.insert(0, nueva);
        let viejo = std::mem::take(&mut self.diario);
        self.diario = self.nombre_nuevo("diario");
        self.escribir_manifiesto()?;
        let _ = self.disco.borrar(&viejo);
        Ok(())
    }

    fn escribir_tabla(&mut self, registros: &[Registro]) -> io::Result<Tabla> {
        let nombre = self.nombre_nuevo("tabla");
        self.disco.anadir(&nombre, &tabla::construir(registros))?;
        self.disco.sincronizar(&nombre)?;
        Tabla::abrir(&self.disco, &nombre)
    }

    fn compactar(&mut self) -> Result<(), ErrorBase> {
        if self.rota {
            return Err(ErrorBase::Rota);
        }
        let mut todos = Vec::new();
        for t in &self.tablas {
            todos.append(&mut t.todos(&self.disco)?);
        }
        todos.sort_by(|a, b| a.orden().cmp(&b.orden()));
        let quedan = podar(
            todos,
            self.fotos.keys().next().copied().unwrap_or(self.version),
        );
        let resultado = self.cambiar_tablas(&quedan);
        self.rota = resultado.is_err();
        resultado
    }

    fn cambiar_tablas(&mut self, registros: &[Registro]) -> Result<(), ErrorBase> {
        let nuevas = if registros.is_empty() {
            vec![]
        } else {
            vec![self.escribir_tabla(registros)?]
        };
        let viejas = std::mem::replace(&mut self.tablas, nuevas);
        self.escribir_manifiesto()?;
        for t in viejas {
            let _ = self.disco.borrar(&t.nombre);
        }
        Ok(())
    }
}

/// Quita las versiones que ninguna foto, desde la más vieja, puede llegar a ver.
fn podar(ordenados: Vec<Registro>, foto_mas_vieja: u64) -> Vec<Registro> {
    let mut salida: Vec<Registro> = Vec::new();
    let mut resuelta: Option<Clave> = None;
    for r in ordenados {
        if resuelta.as_ref() == Some(&r.clave) {
            continue; // hay otra más nueva que ya ven todos
        }
        if r.version <= foto_mas_vieja {
            resuelta = Some(r.clave.clone());
            if r.valor.is_none() {
                continue; // no queda nada debajo que esconder
            }
        }
        salida.push(r);
    }
    salida
}

/// Un conjunto de cambios que ocurre entero o no ocurre.
pub struct Transaccion<D: Disco> {
    base: Base<D>,
    foto: u64,
    cambios: BTreeMap<Clave, Valor>,
}

impl<D: Disco> Transaccion<D> {
    pub fn leer(&self, clave: impl AsRef<[u8]>) -> Result<Valor, ErrorBase> {
        let clave = clave.as_ref();
        if let Some(propio) = self.cambios.get(clave) {
            return Ok(propio.clone());
        }
        Ok(self
            .base
            .interior()
            .buscar(clave, self.foto)?
            .and_then(|(_, valor)| valor))
    }

    pub fn poner(&mut self, clave: impl Into<Vec<u8>>, valor: impl Into<Vec<u8>>) {
        self.cambios.insert(clave.into(), Some(valor.into()));
    }

    pub fn borrar(&mut self, clave: impl Into<Vec<u8>>) {
        self.cambios.insert(clave.into(), None);
    }

    /// Las parejas cuya clave empieza por `prefijo`, en orden.
    pub fn con_prefijo(&self, prefijo: impl AsRef<[u8]>) -> Result<Vec<Pareja>, ErrorBase> {
        let prefijo = prefijo.as_ref();
        let i = self.base.interior();
        let mut vistos: BTreeMap<Clave, (u64, Valor)> = BTreeMap::new();
        let mut mirar = |clave: &Clave, version: u64, valor: &Valor| {
            if clave.starts_with(prefijo)
                && version <= self.foto
                && vistos.get(clave).is_none_or(|v| v.0 < version)
            {
                vistos.insert(clave.clone(), (version, valor.clone()));
            }
        };
        for ((k, v), valor) in &i.memoria {
            mirar(k, v.0, valor);
        }
        for t in &i.tablas {
            for r in t.todos(&i.disco)? {
                mirar(&r.clave, r.version, &r.valor);
            }
        }
        for (k, valor) in self.cambios.iter().filter(|(k, _)| k.starts_with(prefijo)) {
            vistos.insert(k.clone(), (u64::MAX, valor.clone()));
        }
        Ok(vistos
            .into_iter()
            .filter_map(|(k, (_, v))| Some((k, v?)))
            .collect())
    }

    /// Guarda todos los cambios. Con `Ok`, sobreviven a un corte.
    pub fn confirmar(self) -> Result<u64, ErrorBase> {
        if self.cambios.is_empty() {
            return Ok(self.foto);
        }
        self.base.interior().confirmar(self.foto, &self.cambios)
    }
}

impl<D: Disco> Drop for Transaccion<D> {
    fn drop(&mut self) {
        let mut i = self.base.interior();
        if let Some(n) = i.fotos.get_mut(&self.foto) {
            *n -= 1;
            if *n == 0 {
                i.fotos.remove(&self.foto);
            }
        }
    }
}
