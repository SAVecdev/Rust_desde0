use std::io;

fn preguntar(pregunta: &str) -> io::Result<String> {
    println!("{pregunta}");
    let mut linea = String::new();
    let bytes = io::stdin().read_line(&mut linea)?;
    if bytes == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Falta una respuesta",
        ));
    }
    Ok(linea.trim().to_owned())
}

fn tarjeta(nombre: &str, meta: &str) -> String {
    let nombre = if nombre.is_empty() {
        "Visitante"
    } else {
        nombre
    };
    let meta = if meta.is_empty() {
        "Explorar Rust"
    } else {
        meta
    };
    format!("--- Mi ficha ---\nNombre: {nombre}\nMeta: {meta}")
}

fn main() -> io::Result<()> {
    let nombre = preguntar("¿Cómo te llamas?")?;
    let meta = preguntar("¿Qué quieres aprender?")?;
    println!("{}", tarjeta(&nombre, &meta));
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::tarjeta;

    #[test]
    fn conserva_texto() {
        assert_eq!(
            tarjeta("Inés", "Crear juegos"),
            "--- Mi ficha ---\nNombre: Inés\nMeta: Crear juegos"
        );
    }

    #[test]
    fn admite_dos_respuestas_vacias() {
        assert_eq!(
            tarjeta("", ""),
            "--- Mi ficha ---\nNombre: Visitante\nMeta: Explorar Rust"
        );
    }

    #[test]
    fn sustituye_solo_el_campo_vacio() {
        assert!(tarjeta("", "Robótica").ends_with("Nombre: Visitante\nMeta: Robótica"));
        assert!(tarjeta("José", "").ends_with("Nombre: José\nMeta: Explorar Rust"));
    }
}
