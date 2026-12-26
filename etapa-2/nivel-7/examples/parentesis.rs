fn cuadran(texto: &str) -> bool {
    let mut abiertos = Vec::new();
    for c in texto.chars() {
        match c {
            '(' => abiertos.push(')'),
            '[' => abiertos.push(']'),
            '{' => abiertos.push('}'),
            ')' | ']' | '}' if abiertos.pop() != Some(c) => return false,
            _ => {}
        }
    }
    abiertos.is_empty()
}

fn main() {
    for t in ["f(a[1], {b})", "(]", "((", ")("] {
        println!("{t:<14} {}", cuadran(t));
    }
}
