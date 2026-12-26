//! Editor de imágenes. Los filtros son Rust normal y se prueban sin navegador.

pub mod filtros;
pub mod imagen;

use filtros::Filtro;
use imagen::Imagen;
use wasm_bindgen::prelude::*;

const PASOS: usize = 20;

/// Lo que ve JavaScript: una imagen con su historia.
#[wasm_bindgen]
pub struct Editor {
    historia: Vec<Imagen>,
    ahora: usize,
}

#[wasm_bindgen]
impl Editor {
    /// Recibe los píxeles tal como los da un `canvas`.
    #[wasm_bindgen(constructor)]
    pub fn new(ancho: u32, alto: u32, pixeles: Vec<u8>) -> Result<Editor, JsError> {
        let imagen = Imagen::nueva(ancho, alto, pixeles)?;
        Ok(Self {
            historia: vec![imagen],
            ahora: 0,
        })
    }

    /// Aplica un filtro. `fuerza` va de 0 a 100.
    pub fn aplicar(&mut self, nombre: &str, fuerza: u8) -> Result<(), JsError> {
        let filtro: Filtro = nombre.parse()?;
        let nueva = filtro.aplicar(&self.historia[self.ahora], fuerza.min(100));
        self.historia.truncate(self.ahora + 1); // lo deshecho se olvida
        self.historia.push(nueva);
        if self.historia.len() > PASOS {
            self.historia.remove(0);
        }
        self.ahora = self.historia.len() - 1;
        Ok(())
    }

    pub fn deshacer(&mut self) -> bool {
        let puede = self.ahora > 0;
        self.ahora -= usize::from(puede);
        puede
    }

    pub fn rehacer(&mut self) -> bool {
        let puede = self.ahora + 1 < self.historia.len();
        self.ahora += usize::from(puede);
        puede
    }

    #[wasm_bindgen(getter)]
    pub fn ancho(&self) -> u32 {
        self.historia[self.ahora].ancho() as u32
    }

    #[wasm_bindgen(getter)]
    pub fn alto(&self) -> u32 {
        self.historia[self.ahora].alto() as u32
    }

    /// Una copia de los píxeles, lista para `ImageData`.
    pub fn pixeles(&self) -> wasm_bindgen::Clamped<Vec<u8>> {
        wasm_bindgen::Clamped(self.historia[self.ahora].bytes().to_vec())
    }
}
