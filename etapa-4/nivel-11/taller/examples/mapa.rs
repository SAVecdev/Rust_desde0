/// Crea un `HashMap` a partir de parejas `clave => valor`.
macro_rules! mapa {
    ($($clave:expr => $valor:expr),* $(,)?) => {{
        #[allow(unused_mut)] // si no hay parejas, `mut` sobra
        let mut m = ::std::collections::HashMap::new();
        $(m.insert($clave, $valor);)*
        m
    }};
}

fn main() {
    let edades = mapa! {
        "Ana" => 31,
        "Luis" => 28 + 1,
    };
    println!("{:?} {:?}", edades.get("Ana"), edades.get("Luis"));
    let vacio: std::collections::HashMap<u8, u8> = mapa! {};
    println!("{}", vacio.len());
}
