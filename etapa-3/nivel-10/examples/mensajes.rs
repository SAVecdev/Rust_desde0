use std::io::{Error, ErrorKind};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

const MAXIMO: u32 = 64 * 1024;

async fn enviar(salida: &mut (impl AsyncWrite + Unpin), mensaje: &[u8]) -> std::io::Result<()> {
    let largo = u32::try_from(mensaje.len())
        .ok()
        .filter(|n| *n <= MAXIMO)
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "mensaje demasiado largo"))?;
    salida.write_u32(largo).await?;
    salida.write_all(mensaje).await
}

/// `None` si el otro lado ha terminado entre dos mensajes.
async fn recibir(entrada: &mut (impl AsyncRead + Unpin)) -> std::io::Result<Option<Vec<u8>>> {
    let largo = match entrada.read_u32().await {
        Ok(n) => n,
        Err(e) if e.kind() == ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
    };
    if largo > MAXIMO {
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!("anuncian {largo} bytes"),
        ));
    }
    let mut mensaje = vec![0; largo as usize];
    entrada.read_exact(&mut mensaje).await?;
    Ok(Some(mensaje))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    // Un cable de mentira en el que solo caben 3 bytes a la vez.
    let (mut aqui, mut alli) = tokio::io::duplex(3);
    let emisor = async move {
        enviar(&mut aqui, b"hola").await?;
        enviar(&mut aqui, b"").await?;
        enviar(&mut aqui, b"mundo").await
    };
    let receptor = async move {
        while let Some(m) = recibir(&mut alli).await? {
            println!("{:?}", String::from_utf8_lossy(&m));
        }
        Ok(())
    };
    tokio::try_join!(emisor, receptor)?;
    Ok(())
}
