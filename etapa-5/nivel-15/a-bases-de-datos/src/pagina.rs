//! Páginas de 4096 bytes con registros de longitud variable.
//!
//! ```text
//! | suma 4 | cuántos 2 | inicio 2 | ficha 0 | ficha 1 | …  hueco  … | registro 1 | registro 0 |
//! ```

use crate::suma::crc32;
use std::io;

pub const TAMANO: usize = 4096;
const CABECERA: usize = 8;
const FICHA: usize = 4;

/// Una hoja del archivo.
#[derive(Clone)]
pub struct Pagina(Box<[u8; TAMANO]>);

impl Default for Pagina {
    fn default() -> Self {
        Self::nueva()
    }
}

impl Pagina {
    pub fn nueva() -> Self {
        let mut p = Self(Box::new([0; TAMANO]));
        p.poner_u16(6, TAMANO as u16);
        p
    }

    fn u16_en(&self, i: usize) -> usize {
        usize::from(u16::from_le_bytes([self.0[i], self.0[i + 1]]))
    }

    fn poner_u16(&mut self, i: usize, n: u16) {
        self.0[i..i + 2].copy_from_slice(&n.to_le_bytes());
    }

    /// Cuántas fichas hay, contando las borradas.
    pub fn cuantos(&self) -> usize {
        self.u16_en(4)
    }

    /// Bytes que quedan entre las fichas y los registros.
    pub fn hueco(&self) -> usize {
        self.u16_en(6) - CABECERA - self.cuantos() * FICHA
    }

    /// Guarda un registro y devuelve su número de ficha, o `None` si no cabe.
    pub fn insertar(&mut self, registro: &[u8]) -> Option<u16> {
        if registro.is_empty() || self.hueco() < registro.len() + FICHA {
            return None;
        }
        let n = self.cuantos();
        let inicio = self.u16_en(6) - registro.len();
        self.0[inicio..inicio + registro.len()].copy_from_slice(registro);
        let ficha = CABECERA + n * FICHA;
        self.poner_u16(ficha, inicio as u16);
        self.poner_u16(ficha + 2, registro.len() as u16);
        self.poner_u16(4, n as u16 + 1);
        self.poner_u16(6, inicio as u16);
        Some(n as u16)
    }

    /// Busca un registro por su ficha.
    pub fn ver(&self, ficha: u16) -> Option<&[u8]> {
        if usize::from(ficha) >= self.cuantos() {
            return None;
        }
        let i = CABECERA + usize::from(ficha) * FICHA;
        let (inicio, largo) = (self.u16_en(i), self.u16_en(i + 2));
        (largo > 0).then(|| &self.0[inicio..inicio + largo])
    }

    /// Vacía la ficha. El espacio se recupera al llamar a [`Pagina::compactar`].
    pub fn borrar(&mut self, ficha: u16) -> bool {
        if self.ver(ficha).is_none() {
            return false;
        }
        self.poner_u16(CABECERA + usize::from(ficha) * FICHA + 2, 0);
        true
    }

    /// Junta los registros vivos sin cambiar sus fichas.
    pub fn compactar(&mut self) {
        let vieja = self.clone();
        let mut fin = TAMANO;
        for n in 0..self.cuantos() {
            if let Some(r) = vieja.ver(n as u16) {
                fin -= r.len();
                self.0[fin..fin + r.len()].copy_from_slice(r);
                self.poner_u16(CABECERA + n * FICHA, fin as u16);
            }
        }
        self.poner_u16(6, fin as u16);
    }

    /// Los bytes que van tras la suma, para quien prefiera su propio formato.
    pub fn cuerpo(&self) -> &[u8] {
        &self.0[4..]
    }

    pub fn cuerpo_mut(&mut self) -> &mut [u8] {
        &mut self.0[4..]
    }

    /// Calcula la suma y devuelve los bytes listos para el disco.
    pub fn sellar(&mut self) -> &[u8; TAMANO] {
        let suma = crc32(&self.0[4..]);
        self.0[..4].copy_from_slice(&suma.to_le_bytes());
        &self.0
    }

    /// Acepta unos bytes del disco solo si su suma coincide.
    pub fn abrir(bytes: Box<[u8; TAMANO]>) -> io::Result<Self> {
        let suma = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        if suma != crc32(&bytes[4..]) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "página dañada: la suma no coincide",
            ));
        }
        Ok(Self(bytes))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn las_fichas_sobreviven_a_compactar() {
        let mut p = Pagina::nueva();
        let fichas: Vec<u16> = (0..)
            .map_while(|n: u32| p.insertar(format!("registro número {n}").as_bytes()))
            .collect();
        let lleno = p.hueco();
        for f in fichas.iter().step_by(2) {
            assert!(p.borrar(*f));
        }
        p.compactar();
        assert!(p.hueco() > lleno + 1000);
        assert_eq!(p.ver(1), Some(&b"registro n\xC3\xBAmero 1"[..]));
        assert_eq!(p.ver(0), None);
        assert!(!p.borrar(0));
    }

    #[test]
    fn detecta_un_bit_cambiado() {
        let mut p = Pagina::nueva();
        p.insertar(b"hola");
        let mut bytes = Box::new(*p.sellar());
        assert!(Pagina::abrir(bytes.clone()).is_ok());
        bytes[4000] ^= 1;
        assert!(Pagina::abrir(bytes).is_err());
    }
}
