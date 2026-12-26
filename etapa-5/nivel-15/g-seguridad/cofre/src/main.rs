use cofre::cerrado::{Coste, abrir, cerrar};
use cofre::firma;
use ed25519_dalek::SigningKey;
use std::error::Error;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, BufWriter, IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;
use zeroize::Zeroizing;

const USO: &str = "uso:
  cofre cerrar ORIGEN DESTINO      cifra con contraseña
  cofre abrir ORIGEN DESTINO       descifra
  cofre clave NOMBRE               crea NOMBRE.secreta y NOMBRE.publica
  cofre firmar NOMBRE.secreta ARCHIVO
  cofre comprobar NOMBRE.publica ARCHIVO";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let r = match args[..] {
        ["cerrar", de, a] => transformar(de, a, true),
        ["abrir", de, a] => transformar(de, a, false),
        ["clave", nombre] => crear_clave(nombre),
        ["firmar", clave, archivo] => firmar(clave, archivo),
        ["comprobar", clave, archivo] => comprobar(clave, archivo),
        _ => Err(USO.into()),
    };
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

type Res = Result<(), Box<dyn Error>>;

/// Nunca como argumento: los argumentos los ve cualquier programa y quedan en
/// el historial de la terminal.
fn pedir(que: &str) -> io::Result<Zeroizing<String>> {
    if io::stdin().is_terminal() {
        return rpassword::prompt_password(que).map(Zeroizing::new);
    }
    let mut linea = Zeroizing::new(String::new());
    io::stdin().read_line(&mut linea)?;
    Ok(Zeroizing::new(
        linea.trim_end_matches(['\r', '\n']).to_string(),
    ))
}

/// Crea un archivo que no existía. No pisa nada.
fn nuevo(ruta: &Path) -> io::Result<File> {
    OpenOptions::new().write(true).create_new(true).open(ruta)
}

fn transformar(de: &str, a: &str, cifrar: bool) -> Res {
    let contrasena = pedir("Contraseña: ")?;
    if cifrar && contrasena.chars().count() < 12 {
        return Err("usa al menos 12 caracteres: cuatro palabras al azar van bien".into());
    }
    if cifrar && io::stdin().is_terminal() && pedir("Otra vez: ")? != contrasena {
        return Err("no coinciden".into());
    }
    let origen = BufReader::new(File::open(de)?);
    if Path::new(a).exists() {
        return Err(format!("{a} ya existe").into());
    }
    // A un nombre provisional: solo se pone el bueno si todo sale bien.
    let provisional = format!("{a}.a-medias");
    let resultado = (|| -> Res {
        let mut destino = BufWriter::new(nuevo(Path::new(&provisional))?);
        if cifrar {
            cerrar(origen, &mut destino, &contrasena, Coste::default())?;
        } else {
            abrir(origen, &mut destino, &contrasena)?;
        }
        destino.flush()?;
        destino.get_ref().sync_all()?;
        Ok(fs::rename(&provisional, a)?)
    })();
    if resultado.is_err() {
        let _ = fs::remove_file(&provisional);
    }
    resultado
}

fn crear_clave(nombre: &str) -> Res {
    let clave = firma::nueva_clave()?;
    nuevo(format!("{nombre}.secreta").as_ref())?.write_all(clave.as_bytes())?;
    nuevo(format!("{nombre}.publica").as_ref())?.write_all(clave.verifying_key().as_bytes())?;
    println!("{nombre}.publica se reparte. {nombre}.secreta no sale de aquí.");
    Ok(())
}

fn exactos<const N: usize>(ruta: &str) -> Result<Zeroizing<[u8; N]>, Box<dyn Error>> {
    let b = Zeroizing::new(fs::read(ruta)?);
    let b = <[u8; N]>::try_from(&b[..]);
    Ok(Zeroizing::new(
        b.map_err(|_| format!("{ruta} no mide {N} bytes"))?,
    ))
}

fn firmar(clave: &str, archivo: &str) -> Res {
    let clave = SigningKey::from_bytes(&*exactos::<32>(clave)?);
    let firma = firma::firmar(&clave, &fs::read(archivo)?);
    fs::write(format!("{archivo}.firma"), firma)?;
    println!("escrito {archivo}.firma");
    Ok(())
}

fn comprobar(clave: &str, archivo: &str) -> Res {
    let firma = exactos::<64>(&format!("{archivo}.firma"))?;
    if firma::es_suya(&*exactos::<32>(clave)?, &fs::read(archivo)?, &firma) {
        println!("la firma es buena");
        Ok(())
    } else {
        Err("LA FIRMA NO COINCIDE: no uses este archivo".into())
    }
}
