use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{Duration, sleep};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let puerta = TcpListener::bind("127.0.0.1:0").await?;
    let mut cliente = TcpStream::connect(puerta.local_addr()?).await?;
    let (mut servidor, _) = puerta.accept().await?;

    cliente.write_all(b"hola").await?;
    cliente.write_all(b"mundo").await?;
    sleep(Duration::from_millis(50)).await;

    let mut trozo = [0_u8; 1024];
    let n = servidor.read(&mut trozo).await?;
    println!("con sitio de sobra: {:?}", str::from_utf8(&trozo[..n]));

    cliente.write_all(b"hola").await?;
    let mut poco = [0_u8; 3];
    let n = servidor.read(&mut poco).await?;
    println!("con poco sitio: {:?}", str::from_utf8(&poco[..n]));
    Ok(())
}
