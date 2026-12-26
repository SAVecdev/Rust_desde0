#[derive(Debug, PartialEq)]
struct Ajuste<'a> {
    clave: &'a str,
    valor: &'a str,
}

impl<'a> Ajuste<'a> {
    fn leer(linea: &'a str) -> Option<Self> {
        let (clave, valor) = linea.split_once('=')?;
        Some(Self {
            clave: clave.trim(),
            valor: valor.trim(),
        })
    }

    fn como_numero(&self) -> Option<u32> {
        self.valor.parse().ok()
    }
}

fn main() {
    let texto = String::from("tienda = Ferretería Ruiz\ncaja = 3\n# comentario\n");
    let mut ajustes = Vec::new();
    for linea in texto.lines() {
        if let Some(ajuste) = Ajuste::leer(linea) {
            ajustes.push(ajuste);
        }
    }
    for a in &ajustes {
        println!("{} → {} ({:?})", a.clave, a.valor, a.como_numero());
    }
}
