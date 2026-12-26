use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

async fn atender(mut conexion: TcpStream) -> std::io::Result<()> {
    let mut trozo = [0_u8; 1024];
    loop {
        let n = conexion.read(&mut trozo).await?;
        if n == 0 {
            println!("servidor: han colgado");
            return Ok(());
        }
        conexion.write_all(&trozo[..n]).await?;
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let puerta = TcpListener::bind("127.0.0.1:0").await?;
    let direccion = puerta.local_addr()?;
    let servidor = tokio::spawn(async move {
        let (conexion, _quien) = puerta.accept().await?;
        atender(conexion).await
    });

    let mut cliente = TcpStream::connect(direccion).await?;
    cliente.write_all(b"hola").await?;
    let mut vuelta = [0_u8; 4];
    cliente.read_exact(&mut vuelta).await?;
    println!("cliente: me devuelven {:?}", str::from_utf8(&vuelta));
    drop(cliente);

    servidor.await??;
    Ok(())
}
