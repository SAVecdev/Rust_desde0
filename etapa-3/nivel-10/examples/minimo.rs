use std::collections::HashMap;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{Duration, timeout};

const MAX_CABECERAS: u64 = 8 * 1024;
const MAX_CUERPO: usize = 64 * 1024;

#[derive(Debug)]
struct Peticion {
    metodo: String,
    ruta: String,
    cuerpo: Vec<u8>,
}

struct Respuesta(u16, &'static str, String);

async fn leer(conexion: &mut (impl AsyncBufReadExt + Unpin)) -> Result<Peticion, Respuesta> {
    let mal = |que: &str| Respuesta(400, "Bad Request", que.to_string());
    // Un tope para el conjunto de primera línea y cabeceras.
    let mut limitada = conexion.take(MAX_CABECERAS);
    let mut texto = String::new();
    loop {
        let antes = texto.len();
        let n = limitada
            .read_line(&mut texto)
            .await
            .map_err(|_| mal("no es texto"))?;
        if n == 0 {
            return Err(mal("cabeceras cortadas o demasiado largas"));
        }
        if &texto[antes..] == "\r\n" {
            break;
        }
    }

    let mut lineas = texto.lines();
    let mut primera = lineas.next().unwrap_or_default().split(' ');
    let (Some(metodo), Some(ruta), Some("HTTP/1.1"), None) = (
        primera.next(),
        primera.next(),
        primera.next(),
        primera.next(),
    ) else {
        return Err(mal("primera línea"));
    };
    let mut cabeceras = HashMap::new();
    for linea in lineas.take_while(|l| !l.is_empty()) {
        let (nombre, valor) = linea.split_once(':').ok_or_else(|| mal("cabecera"))?;
        // Los nombres no distinguen mayúsculas.
        cabeceras.insert(nombre.to_lowercase(), valor.trim().to_string());
    }

    let largo = match cabeceras.get("content-length") {
        Some(n) => n.parse().map_err(|_| mal("content-length"))?,
        None => 0,
    };
    if largo > MAX_CUERPO {
        return Err(Respuesta(413, "Content Too Large", "demasiado".into()));
    }
    let mut cuerpo = vec![0; largo];
    conexion
        .read_exact(&mut cuerpo)
        .await
        .map_err(|_| mal("cuerpo cortado"))?;
    Ok(Peticion {
        metodo: metodo.to_string(),
        ruta: ruta.to_string(),
        cuerpo,
    })
}

fn responder(p: &Peticion) -> Respuesta {
    match (p.metodo.as_str(), p.ruta.as_str()) {
        ("GET", "/") => Respuesta(200, "OK", "bienvenida\n".into()),
        ("POST", "/eco") => Respuesta(200, "OK", String::from_utf8_lossy(&p.cuerpo).into_owned()),
        (_, "/" | "/eco") => Respuesta(405, "Method Not Allowed", "así no\n".into()),
        _ => Respuesta(404, "Not Found", "aquí no hay nada\n".into()),
    }
}

async fn atender(conexion: TcpStream) -> std::io::Result<()> {
    let mut conexion = BufReader::new(conexion);
    let respuesta = match timeout(Duration::from_secs(5), leer(&mut conexion)).await {
        Ok(Ok(peticion)) => responder(&peticion),
        Ok(Err(respuesta)) => respuesta,
        Err(_) => Respuesta(408, "Request Timeout", "muy lento\n".into()),
    };
    let Respuesta(estado, motivo, cuerpo) = respuesta;
    let texto = format!(
        "HTTP/1.1 {estado} {motivo}\r\ncontent-type: text/plain; charset=utf-8\r\n\
         content-length: {}\r\nconnection: close\r\n\r\n{cuerpo}",
        cuerpo.len()
    );
    conexion.get_mut().write_all(texto.as_bytes()).await?;
    conexion.get_mut().shutdown().await
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let puerta = TcpListener::bind("127.0.0.1:0").await?;
    let base = format!("http://{}", puerta.local_addr()?);
    tokio::spawn(async move {
        while let Ok((conexion, _)) = puerta.accept().await {
            tokio::spawn(atender(conexion));
        }
    });

    let cliente = reqwest::Client::new();
    for peticion in [
        cliente.get(format!("{base}/")),
        cliente.post(format!("{base}/eco")).body("¿hola?\n"),
        cliente.delete(format!("{base}/")),
        cliente.get(format!("{base}/nada")),
    ] {
        let r = peticion.send().await?;
        print!("{}: {}", r.status(), r.text().await?);
    }
    Ok(())
}
