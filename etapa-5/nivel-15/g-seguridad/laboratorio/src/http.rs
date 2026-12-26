//! Lo mínimo de HTTP para usar el recetario desde el navegador o con PowerShell.
use crate::{Peticion, Recetario, Respuesta};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

const CABECERAS: u64 = 8 * 1024;
const CUERPO: u64 = 64 * 1024;

/// Solo escucha en este equipo.
pub fn servir(puerto: u16, app: &mut dyn Recetario) -> io::Result<()> {
    let puerta = TcpListener::bind(("127.0.0.1", puerto))?;
    println!("en http://{}", puerta.local_addr()?);
    for visita in puerta.incoming() {
        if let Err(e) = visita.and_then(|v| conversar(v, app)) {
            eprintln!("conexión perdida: {e}");
        }
    }
    Ok(())
}

fn conversar(visita: TcpStream, app: &mut dyn Recetario) -> io::Result<()> {
    visita.set_read_timeout(Some(Duration::from_secs(5)))?;
    let r = leer(&visita)?.map_or_else(
        || Respuesta::nueva(400, "no te entiendo"),
        |p| app.atender(&p),
    );
    let ficha = r.sesion.map_or(String::new(), |s| {
        format!("Set-Cookie: sesion={s}; HttpOnly; SameSite=Strict; Path=/\r\n")
    });
    write!(
        &visita,
        "HTTP/1.1 {} -\r\nContent-Type: text/html; charset=utf-8\r\n{ficha}\
         X-Content-Type-Options: nosniff\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{}",
        r.codigo,
        r.cuerpo.len(),
        r.cuerpo
    )
}

fn leer(visita: &TcpStream) -> io::Result<Option<Peticion>> {
    let mut lector = BufReader::new(visita);
    let (mut p, mut largo) = (Peticion::default(), 0);
    let mut arriba = lector.by_ref().take(CABECERAS);
    let mut linea = String::new();
    arriba.read_line(&mut linea)?;
    let Some(donde) = linea.split(' ').nth(1).map(str::to_string) else {
        return Ok(None);
    };
    loop {
        linea.clear();
        if arriba.read_line(&mut linea)? == 0 {
            return Ok(None); // cortada, o cabeceras demasiado largas
        }
        let Some((nombre, valor)) = linea.trim_end().split_once(": ") else {
            break;
        };
        match nombre.to_ascii_lowercase().as_str() {
            "content-length" => largo = valor.parse().unwrap_or(u64::MAX),
            "cookie" => {
                p.sesion = valor
                    .split("; ")
                    .find_map(|c| c.strip_prefix("sesion="))
                    .map(str::to_string)
            }
            _ => {}
        }
    }
    if largo > CUERPO {
        return Ok(None);
    }
    let mut cuerpo = String::new();
    lector.take(largo).read_to_string(&mut cuerpo)?;
    let (camino, preguntas) = donde.split_once('?').unwrap_or((&donde, ""));
    p.camino = camino.into();
    for par in preguntas.split('&').chain(cuerpo.split('&')) {
        if let Some((k, v)) = par.split_once('=') {
            p.datos.insert(descifrar(k), descifrar(v));
        }
    }
    Ok(Some(p))
}

/// `a+b%21` es `a b!`.
fn descifrar(t: &str) -> String {
    let b = t.as_bytes();
    let (mut salida, mut i) = (Vec::with_capacity(b.len()), 0);
    while let Some(&c) = b.get(i) {
        let hexadecimal = t.get(i + 1..i + 3).filter(|_| c == b'%');
        match hexadecimal.and_then(|h| u8::from_str_radix(h, 16).ok()) {
            Some(n) => {
                salida.push(n);
                i += 3;
            }
            None => {
                salida.push(if c == b'+' { b' ' } else { c });
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&salida).into_owned()
}
