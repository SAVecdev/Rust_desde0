use futures::stream::{self, Stream, StreamExt};
use std::time::Duration;
use tokio::time::sleep;

struct Pagina {
    libros: Vec<u32>,
    siguiente: Option<u32>,
}

async fn pedir_pagina(numero: u32) -> Pagina {
    sleep(Duration::from_millis(5)).await;
    println!("  (pido la página {numero})");
    let desde = numero * 3;
    Pagina {
        libros: (desde..desde + 3).collect(),
        siguiente: (numero < 9).then_some(numero + 1),
    }
}

fn todos_los_libros() -> impl Stream<Item = u32> {
    stream::unfold(Some(0), |pagina| async move {
        let actual = pedir_pagina(pagina?).await;
        Some((stream::iter(actual.libros), actual.siguiente))
    })
    .flatten()
}

#[tokio::main]
async fn main() {
    let libros: Vec<u32> = todos_los_libros().take(5).collect().await;
    println!("{libros:?}");
}
