use tokio::net::UdpSocket;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let a = UdpSocket::bind("127.0.0.1:0").await?;
    let b = UdpSocket::bind("127.0.0.1:0").await?;
    a.send_to(b"hola", b.local_addr()?).await?;
    a.send_to(b"mundo", b.local_addr()?).await?;

    let mut trozo = [0_u8; 1024];
    for _ in 0..2 {
        let (n, _quien) = b.recv_from(&mut trozo).await?;
        println!("{:?}", str::from_utf8(&trozo[..n]));
    }
    Ok(())
}
