use std::env;
use std::io::{self, BufRead, Read, Write};
use std::process::{Command, ExitCode, Stdio};

fn main() -> io::Result<ExitCode> {
    match env::args().nth(1).as_deref() {
        Some("gritar") => {
            for linea in io::stdin().lock().lines() {
                println!("{}", linea?.to_uppercase());
            }
            return Ok(ExitCode::SUCCESS);
        }
        Some("fallar") => {
            eprintln!("no he podido");
            return Ok(ExitCode::from(3));
        }
        _ => {}
    }
    let yo = env::current_exe()?;

    // 1. Lanzar, esperar y recoger todo lo que escribió.
    let fin = Command::new(&yo).arg("fallar").output()?;
    println!("código {:?}", fin.status.code());
    println!("error: {}", String::from_utf8_lossy(&fin.stderr).trim());

    // 2. Hablar con él mientras vive.
    let mut hijo = Command::new(&yo)
        .arg("gritar")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut hacia = hijo.stdin.take().expect("pedimos una tubería");
    hacia.write_all(b"hola\nadios\n")?;
    drop(hacia); // sin esto, nunca sabría que hemos terminado
    let mut respuesta = String::new();
    hijo.stdout
        .take()
        .expect("pedimos una tubería")
        .read_to_string(&mut respuesta)?;
    print!("{respuesta}");
    println!("{}", hijo.wait()?.success());
    Ok(ExitCode::SUCCESS)
}
