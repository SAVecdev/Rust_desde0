//! Un número fijo de páginas en memoria para un archivo de cualquier tamaño.

use crate::pagina::{Pagina, TAMANO};
use std::collections::HashMap;
use std::io::{self, Read, Seek, SeekFrom, Write};

struct Marco {
    numero: u32,
    pagina: Pagina,
    sucia: bool,
    uso: u64,
}

/// Contadores para saber si la caché sirve de algo.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Cuentas {
    pub aciertos: u64,
    pub lecturas: u64,
    pub escrituras: u64,
}

pub struct Cache<A> {
    archivo: A,
    paginas: u32,
    marcos: Vec<Marco>,
    donde: HashMap<u32, usize>,
    capacidad: usize,
    reloj: u64,
    pub cuentas: Cuentas,
}

impl<A: Read + Write + Seek> Cache<A> {
    /// Abre un archivo de páginas y guardará como mucho `capacidad` en memoria.
    pub fn abrir(mut archivo: A, capacidad: usize) -> io::Result<Self> {
        let largo = archivo.seek(SeekFrom::End(0))?;
        Ok(Self {
            archivo,
            paginas: (largo / TAMANO as u64) as u32,
            marcos: Vec::new(),
            donde: HashMap::new(),
            capacidad: capacidad.max(1),
            reloj: 0,
            cuentas: Cuentas::default(),
        })
    }

    /// Cuántas páginas tiene el archivo.
    pub fn paginas(&self) -> u32 {
        self.paginas
    }

    /// Añade una página vacía al final.
    pub fn nueva(&mut self) -> io::Result<u32> {
        let numero = self.paginas;
        let i = self.sitio()?;
        self.colocar(
            i,
            Marco {
                numero,
                pagina: Pagina::nueva(),
                sucia: true,
                uso: 0,
            },
        );
        self.paginas += 1;
        Ok(numero)
    }

    pub fn ver(&mut self, numero: u32) -> io::Result<&Pagina> {
        let i = self.traer(numero)?;
        Ok(&self.marcos[i].pagina)
    }

    /// Presta la página para modificarla y la marca como pendiente de escribir.
    pub fn cambiar(&mut self, numero: u32) -> io::Result<&mut Pagina> {
        let i = self.traer(numero)?;
        self.marcos[i].sucia = true;
        Ok(&mut self.marcos[i].pagina)
    }

    /// Escribe todas las páginas pendientes.
    pub fn guardar(&mut self) -> io::Result<()> {
        for i in 0..self.marcos.len() {
            self.escribir(i)?;
        }
        self.archivo.flush()
    }

    fn traer(&mut self, numero: u32) -> io::Result<usize> {
        self.reloj += 1;
        if let Some(&i) = self.donde.get(&numero) {
            self.cuentas.aciertos += 1;
            self.marcos[i].uso = self.reloj;
            return Ok(i);
        }
        if numero >= self.paginas {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("no existe la página {numero}"),
            ));
        }
        let mut bytes = Box::new([0; TAMANO]);
        self.archivo
            .seek(SeekFrom::Start(u64::from(numero) * TAMANO as u64))?;
        self.archivo.read_exact(&mut bytes[..])?;
        self.cuentas.lecturas += 1;
        let pagina = Pagina::abrir(bytes)?;
        let i = self.sitio()?;
        self.colocar(
            i,
            Marco {
                numero,
                pagina,
                sucia: false,
                uso: self.reloj,
            },
        );
        Ok(i)
    }

    /// Un marco libre, echando si hace falta la página que lleva más sin usarse.
    fn sitio(&mut self) -> io::Result<usize> {
        if self.marcos.len() < self.capacidad {
            return Ok(self.marcos.len());
        }
        let i = (0..self.marcos.len())
            .min_by_key(|&i| self.marcos[i].uso)
            .unwrap_or(0);
        self.escribir(i)?;
        self.donde.remove(&self.marcos[i].numero);
        Ok(i)
    }

    fn colocar(&mut self, i: usize, mut marco: Marco) {
        self.reloj += 1;
        marco.uso = self.reloj;
        self.donde.insert(marco.numero, i);
        if i == self.marcos.len() {
            self.marcos.push(marco);
        } else {
            self.marcos[i] = marco;
        }
    }

    fn escribir(&mut self, i: usize) -> io::Result<()> {
        let marco = &mut self.marcos[i];
        if marco.sucia {
            self.archivo
                .seek(SeekFrom::Start(u64::from(marco.numero) * TAMANO as u64))?;
            self.archivo.write_all(marco.pagina.sellar())?;
            marco.sucia = false;
            self.cuentas.escrituras += 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn lo_echado_vuelve_igual() -> io::Result<()> {
        let mut c = Cache::abrir(Cursor::new(Vec::new()), 3)?;
        for n in 0..20_u32 {
            let p = c.nueva()?;
            c.cambiar(p)?.insertar(&n.to_le_bytes());
        }
        for n in (0..20_u32).rev() {
            assert_eq!(c.ver(n)?.ver(0), Some(&n.to_le_bytes()[..]));
        }
        c.guardar()?;
        assert_eq!(c.cuentas.escrituras, 20);
        assert!(c.ver(20).is_err());
        Ok(())
    }
}
