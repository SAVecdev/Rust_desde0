use std::io;

fn main() -> io::Result<()> {
    loop {
        println!("Cantidad de 1 a 20:");
        let mut linea = String::new();
        if io::stdin().read_line(&mut linea)? == 0 {
            println!("Fin de entrada");
            break;
        }
        let numero = match linea.trim().parse::<u32>() {
            Ok(n) => n,
            Err(_) => {
                println!("Se esperaba un entero sin signo");
                continue;
            }
        };
        if !(1..=20).contains(&numero) {
            println!("Fuera de rango");
            continue;
        }
        println!("Aceptado {numero}");
        break;
    }
    Ok(())
}
