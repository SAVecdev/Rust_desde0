use bytes::Bytes;
use futures::{SinkExt, StreamExt};
use tokio_util::codec::{Framed, LengthDelimitedCodec};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let (aqui, alli) = tokio::io::duplex(64);
    let reglas = LengthDelimitedCodec::builder()
        .max_frame_length(1024)
        .new_codec();
    let mut aqui = Framed::new(aqui, reglas.clone());
    let mut alli = Framed::new(alli, reglas);

    aqui.send(Bytes::from_static(b"hola")).await?;
    aqui.send(Bytes::from_static(b"mundo")).await?;
    drop(aqui);
    while let Some(mensaje) = alli.next().await {
        println!("{:?}", mensaje?);
    }
    Ok(())
}
