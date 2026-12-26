use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, copy};
use tokio::net::{TcpListener, TcpStream};

/// Une dos conexiones: lo que entra por una sale por la otra.
async fn unir(a: TcpStream, b: TcpStream) -> std::io::Result<()> {
    let (mut leer_a, mut escribir_a) = a.into_split();
    let (mut leer_b, mut escribir_b) = b.into_split();
    let ida = async {
        copy(&mut leer_a, &mut escribir_b).await?;
        escribir_b.shutdown().await
    };
    let vuelta = async {
        copy(&mut leer_b, &mut escribir_a).await?;
        escribir_a.shutdown().await
    };
    tokio::try_join!(ida, vuelta)?;
    Ok(())
}

async fn persona(
    nombre: &str,
    conexion: TcpStream,
    empieza: bool,
    guion: &[&str],
) -> std::io::Result<()> {
    let (leer, mut escribir) = conexion.into_split();
    let mut lineas = BufReader::new(leer).lines();
    let mut guion = guion.iter();
    if empieza && let Some(frase) = guion.next() {
        escribir.write_all(format!("{frase}\n").as_bytes()).await?;
    }
    while let Some(recibido) = lineas.next_line().await? {
        println!("{nombre} lee: {recibido}");
        match guion.next() {
            Some(frase) => escribir.write_all(format!("{frase}\n").as_bytes()).await?,
            None => break,
        }
    }
    escribir.shutdown().await
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let puerta = TcpListener::bind("127.0.0.1:0").await?;
    let direccion = puerta.local_addr()?;
    let servidor = async {
        let (a, _) = puerta.accept().await?;
        let (b, _) = puerta.accept().await?;
        unir(a, b).await
    };
    let ana = async {
        let c = TcpStream::connect(direccion).await?;
        persona("Ana", c, true, &["¿Vienes?", "A las ocho"]).await
    };
    let luis = async {
        let c = TcpStream::connect(direccion).await?;
        persona("Luis", c, false, &["¿A qué hora?", "Hecho"]).await
    };
    tokio::try_join!(servidor, ana, luis)?;
    Ok(())
}
