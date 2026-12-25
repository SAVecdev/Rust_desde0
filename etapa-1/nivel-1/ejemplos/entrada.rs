use std::io;

fn main() -> io::Result<()> {
    let mut linea = String::new();
    io::stdin().read_line(&mut linea)?;
    println!("Bytes: {} | Texto: [{}]", linea.len(), linea.trim());
    Ok(())
}
