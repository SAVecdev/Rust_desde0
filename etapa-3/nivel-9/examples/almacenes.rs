use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;
use tokio::time::sleep;

trait Almacen {
    async fn guardar(&self, clave: &str, texto: &str);
    async fn leer(&self, clave: &str) -> Option<String>;
}

#[derive(Default)]
struct Memoria(Mutex<HashMap<String, String>>);

impl Almacen for Memoria {
    async fn guardar(&self, clave: &str, texto: &str) {
        self.0.lock().unwrap().insert(clave.into(), texto.into());
    }

    async fn leer(&self, clave: &str) -> Option<String> {
        self.0.lock().unwrap().get(clave).cloned()
    }
}

struct Lento<A>(A);

impl<A: Almacen> Almacen for Lento<A> {
    async fn guardar(&self, clave: &str, texto: &str) {
        sleep(Duration::from_millis(20)).await;
        self.0.guardar(clave, texto).await;
    }

    async fn leer(&self, clave: &str) -> Option<String> {
        sleep(Duration::from_millis(20)).await;
        self.0.leer(clave).await
    }
}

async fn anotar(almacen: &impl Almacen, clave: &str, linea: &str) {
    let texto = almacen.leer(clave).await.unwrap_or_default();
    almacen.guardar(clave, &format!("{texto}{linea}. ")).await;
}

#[tokio::main]
async fn main() {
    let rapido = Memoria::default();
    anotar(&rapido, "lunes", "comprar pan").await;
    anotar(&rapido, "lunes", "llamar a Eva").await;
    println!("{:?}", rapido.leer("lunes").await);

    let lento = Lento(Memoria::default());
    anotar(&lento, "martes", "descansar").await;
    println!("{:?}", lento.leer("martes").await);
}
