use std::fmt::Display;

/// Añade `unir` a todo lo que se pueda recorrer y mostrar.
trait Unir {
    fn unir(self, separador: &str) -> String;
}

impl<I> Unir for I
where
    I: IntoIterator,
    I::Item: Display,
{
    fn unir(self, separador: &str) -> String {
        let mut salida = String::new();
        for (i, cosa) in self.into_iter().enumerate() {
            if i > 0 {
                salida.push_str(separador);
            }
            salida.push_str(&cosa.to_string());
        }
        salida
    }
}

fn main() {
    println!("{}", vec![3, 5, 8].unir(" · "));
    println!("{}", ["pan", "queso"].unir(" y "));
    println!("{}", (1..=4).map(|n| n * n).unir(", "));
}
