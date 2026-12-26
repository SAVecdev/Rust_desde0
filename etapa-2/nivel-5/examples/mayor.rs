fn mayor<T: PartialOrd>(datos: &[T]) -> Option<&T> {
    let mut mejor = datos.first()?;
    for dato in datos {
        if dato > mejor {
            mejor = dato;
        }
    }
    Some(mejor)
}

fn main() {
    println!("{:?}", mayor(&[3, 9, 4]));
    println!("{:?}", mayor(&[2.5, 0.1]));
    println!("{:?}", mayor(&["pera", "uva", "kiwi"]));
    println!("{:?}", mayor::<u32>(&[]));
}
