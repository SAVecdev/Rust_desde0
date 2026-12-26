struct Ficha(&'static str);

impl Drop for Ficha {
    fn drop(&mut self) {
        println!("  se libera {}", self.0);
    }
}

fn main() {
    let _a = Ficha("A");
    println!("Nace A");
    {
        let _b = Ficha("B");
        println!("Nace B, dentro del bloque");
    }
    println!("Bloque cerrado");
    let _c = Ficha("C");
    println!("Nace C, fin de main");
}
