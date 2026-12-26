//! Lo que viaja desde el núcleo hasta el programa normal. Lo compilan los dos.

/// `repr(C)` fija el orden de los campos: cada lado lo compila por su cuenta.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Suceso {
    pub pid: u32,
    pub programa: [u8; 16],
    pub archivo: [u8; 128],
}
