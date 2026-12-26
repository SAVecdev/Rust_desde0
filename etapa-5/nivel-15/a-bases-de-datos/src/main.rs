use almacen::base::{Base, ErrorBase, Transaccion};
use almacen::disco::DiscoReal;
use std::io::{self, BufRead};
use std::process::ExitCode;

const AYUDA: &str = "\
poner CLAVE VALOR   guarda un valor
ver CLAVE           lo muestra
borrar CLAVE        lo quita
lista [PREFIJO]     muestra las claves que empiezan así
empezar             abre una transacción
confirmar           la guarda entera
deshacer            la abandona
compactar           junta las tablas
estado              muestra cómo está la base por dentro";

fn main() -> ExitCode {
    let Some(carpeta) = std::env::args().nth(1) else {
        eprintln!("uso: almacen CARPETA");
        return ExitCode::from(2);
    };
    match atender(&carpeta) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn atender(carpeta: &str) -> Result<(), ErrorBase> {
    let base = Base::abrir(DiscoReal::abrir(carpeta)?, 1 << 20)?;
    let mut abierta: Option<Transaccion<DiscoReal>> = None;
    for linea in io::stdin().lock().lines() {
        let linea = linea?;
        let (orden, resto) = linea.trim().split_once(' ').unwrap_or((linea.trim(), ""));
        match (orden, resto) {
            ("", _) => {}
            ("ayuda", _) => println!("{AYUDA}"),
            ("estado", _) => println!("{:?}", base.resumen()),
            ("compactar", _) => base.compactar()?,
            ("empezar", _) if abierta.is_some() => println!("ya hay una transacción abierta"),
            ("empezar", _) => abierta = Some(base.empezar()),
            ("deshacer", _) => abierta = None,
            ("confirmar", _) => match abierta.take() {
                Some(tx) => informar(tx.confirmar())?,
                None => println!("no hay ninguna transacción abierta"),
            },
            _ => {
                // Sin transacción abierta, cada orden es una transacción entera.
                let suelta = abierta.is_none();
                let mut tx = abierta.take().unwrap_or_else(|| base.empezar());
                let cambia = ejecutar(&mut tx, orden, resto)?;
                if !suelta {
                    abierta = Some(tx);
                } else if cambia {
                    informar(tx.confirmar())?;
                }
            }
        }
    }
    Ok(())
}

fn ejecutar(tx: &mut Transaccion<DiscoReal>, orden: &str, resto: &str) -> Result<bool, ErrorBase> {
    match (orden, resto.split_once(' ')) {
        ("poner", Some((clave, valor))) => {
            tx.poner(clave, valor);
            return Ok(true);
        }
        ("borrar", None) if !resto.is_empty() => {
            tx.borrar(resto);
            return Ok(true);
        }
        ("ver", None) => match tx.leer(resto)? {
            Some(valor) => println!("{}", String::from_utf8_lossy(&valor)),
            None => println!("(nada)"),
        },
        ("lista", None) => {
            for (clave, valor) in tx.con_prefijo(resto)? {
                println!(
                    "{} = {}",
                    String::from_utf8_lossy(&clave),
                    String::from_utf8_lossy(&valor)
                );
            }
        }
        _ => println!("no entiendo «{orden}»; escribe ayuda"),
    }
    Ok(false)
}

fn informar(resultado: Result<u64, ErrorBase>) -> Result<(), ErrorBase> {
    match resultado {
        Ok(version) => println!("guardado, versión {version}"),
        Err(e @ ErrorBase::Conflicto(_)) => println!("{e}: repite la transacción"),
        Err(e) => return Err(e),
    }
    Ok(())
}
