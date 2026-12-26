use encierro::jefe::{Limites, encargar};
use std::io::{self, Read};
use std::process::ExitCode;

fn main() -> io::Result<ExitCode> {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("obrero") {
        let memoria = args.next().and_then(|m| m.parse().ok()).unwrap_or(64 << 20);
        encierro::obrero::trabajar(memoria)?;
        return Ok(ExitCode::SUCCESS);
    }
    let mut datos = Vec::new();
    io::stdin().read_to_end(&mut datos)?;
    let yo = std::env::current_exe()?;
    println!("{:?}", encargar(&yo, &datos, Limites::default())?);
    Ok(ExitCode::SUCCESS)
}
