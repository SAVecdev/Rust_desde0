use std::collections::{BTreeMap, HashMap};

fn contar(texto: &str) -> HashMap<String, u32> {
    let mut veces = HashMap::new();
    for palabra in texto.split(|c: char| !c.is_alphanumeric()) {
        if !palabra.is_empty() {
            *veces.entry(palabra.to_lowercase()).or_insert(0) += 1;
        }
    }
    veces
}

fn indice(texto: &str) -> BTreeMap<String, Vec<usize>> {
    let mut lineas: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, linea) in texto.lines().enumerate() {
        for palabra in linea.split_whitespace() {
            lineas
                .entry(palabra.to_lowercase())
                .or_default()
                .push(i + 1);
        }
    }
    lineas
}

fn main() {
    let texto = "el faro del puerto\nel puerto duerme\nduerme el faro";
    let veces = contar(texto);
    println!("«el» aparece {:?}", veces.get("el"));
    println!("«barco» aparece {:?}", veces.get("barco"));
    for (palabra, lineas) in indice(texto) {
        println!("{palabra:<8}{lineas:?}");
    }
}
