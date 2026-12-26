use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Receta {
    nombre: String,
    minutos: u32,
    ingredientes: Vec<Ingrediente>,
    #[serde(default)]
    favorita: bool,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Ingrediente {
    nombre: String,
    gramos: Option<u32>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let r = Receta {
        nombre: String::from("Tortilla"),
        minutos: 40,
        ingredientes: vec![
            Ingrediente {
                nombre: "patata".into(),
                gramos: Some(600),
            },
            Ingrediente {
                nombre: "sal".into(),
                gramos: None,
            },
        ],
        favorita: true,
    };

    let json = serde_json::to_string(&r)?;
    println!("{json}");

    let vuelta: Receta = serde_json::from_str(&json)?;
    println!("¿Igual? {}", vuelta == r);

    let antigua = r#"{"nombre": "Pan", "minutos": 180, "ingredientes": []}"#;
    let pan: Receta = serde_json::from_str(antigua)?;
    println!("{} favorita: {}", pan.nombre, pan.favorita);
    Ok(())
}
