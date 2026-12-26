use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(try_from = "u8")]
struct Porcentaje(u8);

impl TryFrom<u8> for Porcentaje {
    type Error = String;

    fn try_from(n: u8) -> Result<Self, String> {
        if n <= 100 {
            Ok(Self(n))
        } else {
            Err(format!("{n} no es un porcentaje"))
        }
    }
}

fn main() {
    println!("{:?}", serde_json::from_str::<Porcentaje>("80"));
    match serde_json::from_str::<Porcentaje>("130") {
        Ok(p) => println!("se coló {}", p.0),
        Err(e) => println!("error: {e}"),
    }
}
