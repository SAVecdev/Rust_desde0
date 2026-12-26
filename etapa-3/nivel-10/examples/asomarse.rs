use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let puerta = TcpListener::bind("127.0.0.1:0").await?;
    let direccion = puerta.local_addr()?;
    let servidor = tokio::spawn(async move {
        let (mut conexion, _) = puerta.accept().await?;
        let mut trozo = [0_u8; 2048];
        let n = conexion.read(&mut trozo).await?;
        let respuesta = "HTTP/1.1 200 OK\r\ncontent-length: 6\r\n\r\nbuenas";
        conexion.write_all(respuesta.as_bytes()).await?;
        anyhow::Ok(String::from_utf8_lossy(&trozo[..n]).into_owned())
    });

    let respuesta = reqwest::get(format!("http://{direccion}/libros?autor=unamuno")).await?;
    println!("{} con {:?}", respuesta.status(), respuesta.text().await?);
    println!(
        "---\n{}",
        servidor
            .await??
            .replace(&direccion.to_string(), "ejemplo.es")
    );
    Ok(())
}
