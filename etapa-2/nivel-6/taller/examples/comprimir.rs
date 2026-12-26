fn comprimir(texto: &str) -> String {
    let mut salida = String::new();
    let mut letras = texto.chars().peekable();
    while let Some(c) = letras.next() {
        let mut veces = 1;
        while letras.next_if_eq(&c).is_some() {
            veces += 1;
        }
        salida.push_str(&format!("{veces}{c}"));
    }
    salida
}

fn expandir(texto: &str) -> String {
    let mut salida = String::new();
    let mut veces = 0;
    for c in texto.chars() {
        if let Some(d) = c.to_digit(10) {
            veces = veces * 10 + d as usize;
        } else {
            salida.extend(std::iter::repeat_n(c, veces));
            veces = 0;
        }
    }
    salida
}

fn main() {
    println!("{} {}", comprimir("aaabcc"), expandir("3a1b2c"));
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn un_ejemplo() {
        assert_eq!(expandir(&comprimir("aaabcc")), "aaabcc");
    }

    proptest! {
        #[test]
        fn ida_y_vuelta(texto in "[^0-9]*") {
            prop_assert_eq!(expandir(&comprimir(&texto)), texto);
        }
    }
}
