use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Configuracion {
    moneda: String,
    decimales: u8,
}

impl Default for Configuracion {
    fn default() -> Self {
        Self {
            moneda: "EUR".into(),
            decimales: 2,
        }
    }
}

fn main() {
    println!("{:?}", toml::from_str::<Configuracion>("moneda = 'MXN'"));
    if let Err(e) = toml::from_str::<Configuracion>("decimales = 0\nmonda = 'JPY'") {
        println!("{e}");
    }
}
