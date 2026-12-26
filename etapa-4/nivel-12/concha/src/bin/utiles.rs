//! Programas diminutos para probar `concha` igual en Windows y en Linux.

use std::env;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

fn main() -> io::Result<ExitCode> {
    let argumentos: Vec<String> = env::args().skip(1).collect();
    let argumentos: Vec<&str> = argumentos.iter().map(String::as_str).collect();
    let mut salida = io::stdout().lock();
    match argumentos[..] {
        ["eco", ref resto @ ..] => writeln!(salida, "{}", resto.join(" "))?,
        ["mayusculas"] => {
            for linea in io::stdin().lock().lines() {
                writeln!(salida, "{}", linea?.to_uppercase())?;
            }
        }
        ["contar"] => writeln!(salida, "{}", io::stdin().lock().lines().count())?,
        ["numeros", n] => {
            for i in 1..=n.parse::<u64>().map_err(io::Error::other)? {
                writeln!(salida, "{i}")?;
            }
        }
        ["dormir", ms] => {
            thread::sleep(Duration::from_millis(ms.parse().map_err(io::Error::other)?))
        }
        ["fallar", n] => return Ok(ExitCode::from(n.parse::<u8>().map_err(io::Error::other)?)),
        _ => {
            eprintln!("Uso: utiles eco|mayusculas|contar|numeros N|dormir MS|fallar N");
            return Ok(ExitCode::from(2));
        }
    }
    Ok(ExitCode::SUCCESS)
}
