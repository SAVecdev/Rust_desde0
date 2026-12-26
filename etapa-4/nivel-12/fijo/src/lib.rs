//! Textos con sitio para `N` bytes, sin pedir memoria.
//!
//! Funciona sin sistema operativo. Con la opción `std`, activada por defecto,
//! se integra además con la biblioteca estándar.

#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

use core::fmt;

/// Un texto de `N` bytes como mucho.
#[derive(Clone, Copy)]
pub struct Texto<const N: usize> {
    // Los primeros `largo` bytes son UTF-8 correcto.
    bytes: [u8; N],
    largo: usize,
}

/// No quedaba sitio. El texto no ha cambiado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lleno;

impl<const N: usize> Texto<N> {
    /// Un texto vacío.
    pub const fn nuevo() -> Self {
        Self {
            bytes: [0; N],
            largo: 0,
        }
    }

    /// Añade un trozo entero, o nada si no cabe.
    pub fn anadir(&mut self, trozo: &str) -> Result<(), Lleno> {
        let hueco = self
            .bytes
            .get_mut(self.largo..self.largo + trozo.len())
            .ok_or(Lleno)?;
        hueco.copy_from_slice(trozo.as_bytes());
        self.largo += trozo.len();
        Ok(())
    }

    /// Lo escrito hasta ahora.
    pub fn como_str(&self) -> &str {
        str::from_utf8(&self.bytes[..self.largo]).expect("solo se añaden trozos de texto")
    }

    /// Una copia en memoria pedida al asignador.
    #[cfg(feature = "alloc")]
    pub fn a_string(&self) -> alloc::string::String {
        self.como_str().into()
    }
}

impl<const N: usize> Default for Texto<N> {
    fn default() -> Self {
        Self::nuevo()
    }
}

/// Permite usar `write!` sobre un `Texto`.
impl<const N: usize> fmt::Write for Texto<N> {
    fn write_str(&mut self, trozo: &str) -> fmt::Result {
        self.anadir(trozo).map_err(|Lleno| fmt::Error)
    }
}

impl<const N: usize> fmt::Debug for Texto<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.como_str(), f)
    }
}

impl fmt::Display for Lleno {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("el texto no cabe")
    }
}

impl core::error::Error for Lleno {}

#[cfg(feature = "std")]
impl From<Lleno> for std::io::Error {
    fn from(lleno: Lleno) -> Self {
        std::io::Error::new(std::io::ErrorKind::StorageFull, lleno)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use core::fmt::Write;

    #[test]
    fn escribe_hasta_llenarse() {
        let mut t: Texto<8> = Texto::nuevo();
        write!(t, "{}+{}", 12, 34).unwrap();
        assert_eq!(t.como_str(), "12+34");
        assert_eq!(t.anadir("demasiado"), Err(Lleno));
        assert_eq!(t.como_str(), "12+34");
        assert_eq!(t.anadir("ñ!"), Ok(()));
        assert_eq!(t.anadir("x"), Err(Lleno));
    }

    #[cfg(feature = "std")]
    #[test]
    fn se_convierte_en_error_de_entrada_y_salida() {
        fn guardar() -> std::io::Result<()> {
            Texto::<1>::nuevo().anadir("no")?;
            Ok(())
        }
        assert_eq!(
            guardar().unwrap_err().kind(),
            std::io::ErrorKind::StorageFull
        );
    }
}
