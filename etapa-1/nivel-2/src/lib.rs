use std::io;

pub fn leer(pregunta: &str) -> io::Result<String> {
    println!("{pregunta}");
    let mut texto = String::new();
    if io::stdin().read_line(&mut texto)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Falta una respuesta",
        ));
    }
    Ok(texto.trim().to_owned())
}

pub fn numero(pregunta: &str) -> io::Result<f64> {
    loop {
        let texto = leer(pregunta)?;
        match texto.parse::<f64>() {
            Ok(valor) if valor.is_finite() => return Ok(valor),
            _ => println!("Usa un número finito con punto decimal"),
        }
    }
}
