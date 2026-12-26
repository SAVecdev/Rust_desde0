use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Dinero(u32);

impl fmt::Display for Dinero {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{:02} €", self.0 / 100, self.0 % 100)
    }
}

fn main() {
    let precio = Dinero(5990);
    println!("Total: {precio}");
    println!("Para depurar: {precio:?}");
    let texto = precio.to_string();
    println!("{} caracteres", texto.chars().count());
}
