//! Una extensión tranquila: firma los textos.

wit_bindgen::generate!({ path: "../wit", world: "extension" });

use libro::extensiones::diario;

struct Sello;

impl Guest for Sello {
    fn nombre() -> String {
        String::from("sello")
    }

    fn transformar(texto: String) -> Result<String, String> {
        if texto.is_empty() {
            return Err(String::from("no firmo hojas en blanco"));
        }
        diario::anotar(&format!("firmo {} letras", texto.chars().count()));
        Ok(format!("{texto} · Firmado: Rust"))
    }
}

export!(Sello);
