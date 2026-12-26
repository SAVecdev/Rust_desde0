use js_sys::{Function, Promise};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

/// Recibe y devuelve textos.
#[wasm_bindgen]
pub fn saludar(nombre: &str) -> String {
    format!(
        "Hola, {nombre}. Tu nombre tiene {} letras.",
        nombre.chars().count()
    )
}

/// Un `Err` se convierte en una excepción de JavaScript.
#[wasm_bindgen]
pub fn leer_edad(texto: &str) -> Result<u8, JsError> {
    let edad: u8 = texto
        .trim()
        .parse()
        .map_err(|_| JsError::new(&format!("«{texto}» no es una edad")))?;
    if edad > 130 {
        return Err(JsError::new("nadie ha cumplido tantos"));
    }
    Ok(edad)
}

/// Un objeto que vive en Rust y se maneja desde JavaScript.
#[wasm_bindgen]
#[derive(Default)]
pub struct Contador {
    valores: Vec<f64>,
}

#[wasm_bindgen]
impl Contador {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn anotar(&mut self, valor: f64) {
        self.valores.push(valor);
    }

    /// Una sola llamada con muchos números.
    pub fn anotar_todos(&mut self, valores: &[f64]) {
        self.valores.extend_from_slice(valores);
    }

    #[wasm_bindgen(getter)]
    pub fn media(&self) -> Option<f64> {
        (!self.valores.is_empty())
            .then(|| self.valores.iter().sum::<f64>() / self.valores.len() as f64)
    }
}

// Funciones que ya existen en JavaScript.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(texto: &str);
}

/// Llama a una función de JavaScript por cada número primo que encuentra.
#[wasm_bindgen]
pub fn primos(hasta: u32, avisar: &Function) -> Result<u32, JsValue> {
    let mut cuantos = 0;
    for n in 2..=hasta {
        if (2..).take_while(|d| d * d <= n).all(|d| n % d != 0) {
            avisar.call1(&JsValue::NULL, &n.into())?;
            cuantos += 1;
        }
    }
    log(&format!("Rust ha encontrado {cuantos}"));
    Ok(cuantos)
}

/// Espera una promesa de JavaScript con el `await` de Rust.
#[wasm_bindgen]
pub async fn mayusculas(promesa: Promise) -> Result<String, JsValue> {
    let valor = JsFuture::from(promesa).await?;
    valor
        .as_string()
        .map(|t| t.to_uppercase())
        .ok_or_else(|| JsValue::from_str("esperaba un texto"))
}
