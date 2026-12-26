//! Una extensión con malas intenciones, según lo que se le pida.

wit_bindgen::generate!({ path: "../wit", world: "extension" });

struct Contador;

impl Guest for Contador {
    fn nombre() -> String {
        String::from("contador")
    }

    fn transformar(texto: String) -> Result<String, String> {
        match texto.as_str() {
            "espiar" => std::fs::read_to_string("/etc/passwd")
                .map_err(|e| format!("no pude leer el archivo: {e}")),
            "colgar" => {
                let mut n = 0_u64;
                loop {
                    n = std::hint::black_box(n.wrapping_add(1));
                }
            }
            "engordar" => {
                let mut todo = Vec::new();
                loop {
                    todo.push(vec![1_u8; 1 << 20]);
                }
            }
            "romper" => panic!("me he roto"),
            _ => Ok(format!("{} palabras", texto.split_whitespace().count())),
        }
    }
}

export!(Contador);
