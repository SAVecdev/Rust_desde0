//! Los programas de verdad, en procesos separados.

use adaptadores::pedir;
use serde_json::{Value, json};
use std::fs;
use std::io::{BufRead, BufReader};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

struct Servicio {
    hijo: Child,
    direccion: SocketAddr,
}

impl Servicio {
    fn arrancar(programa: &str, argumentos: &[&str]) -> Self {
        let mut hijo = Command::new(programa)
            .args(argumentos)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut linea = String::new();
        BufReader::new(hijo.stdout.take().unwrap())
            .read_line(&mut linea)
            .unwrap();
        let direccion = linea.trim().rsplit(' ').next().unwrap().parse().unwrap();
        Self { hijo, direccion }
    }

    fn pedir(&self, peticion: Value) -> Value {
        pedir(self.direccion, &peticion).unwrap()
    }
}

/// Apagar un servicio en estas pruebas es siempre un corte brusco.
impl Drop for Servicio {
    fn drop(&mut self) {
        let _ = self.hijo.kill();
        let _ = self.hijo.wait();
    }
}

struct Carpeta(PathBuf);

impl Carpeta {
    fn nueva(nombre: &str) -> Self {
        let ruta = std::env::temp_dir().join(format!("servicios-{}-{nombre}", std::process::id()));
        fs::create_dir_all(&ruta).unwrap();
        Self(ruta)
    }

    fn ruta(&self, archivo: &str) -> String {
        self.0.join(archivo).to_str().unwrap().to_string()
    }
}

impl Drop for Carpeta {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn avisos(servicio: &Servicio) -> usize {
    let r = servicio.pedir(json!({ "orden": "avisos", "socio": 1 }));
    r["avisos"].as_array().unwrap().len()
}

fn esperar_hasta(mut condicion: impl FnMut() -> bool) {
    let limite = Instant::now() + Duration::from_secs(15);
    while !condicion() {
        assert!(Instant::now() < limite, "no ha ocurrido a tiempo");
        thread::sleep(Duration::from_millis(50));
    }
}

const ISBN: &str = "9780306406157";

#[test]
fn todo_en_un_programa() {
    let c = Carpeta::nueva("junto");
    let argumentos = [c.ruta("datos"), "127.0.0.1:0".to_string()];
    let argumentos = argumentos.each_ref().map(String::as_str);
    let b = Servicio::arrancar(env!("CARGO_BIN_EXE_biblioteca"), &argumentos);
    assert_eq!(
        b.pedir(json!({ "orden": "alta", "socio": 1 })),
        json!({ "ok": true })
    );
    let r = b.pedir(json!({ "orden": "prestar", "socio": 1, "isbn": ISBN }));
    assert!(r["vence"].as_u64().is_some(), "{r}");
    assert_eq!(avisos(&b), 1);
    drop(b);

    let b = Servicio::arrancar(env!("CARGO_BIN_EXE_biblioteca"), &argumentos);
    let r = b.pedir(json!({ "orden": "prestar", "socio": 1, "isbn": ISBN }));
    assert_eq!(r["error"], "ya tiene ese libro", "se acuerda tras un corte");
    assert_eq!(avisos(&b), 1);
}

#[test]
fn prestar_funciona_aunque_avisos_este_caido() {
    let c = Carpeta::nueva("separado");
    let (datos_avisos, datos) = (c.ruta("avisos"), c.ruta("prestamos"));
    let a = Servicio::arrancar(
        env!("CARGO_BIN_EXE_avisos"),
        &[&datos_avisos, "127.0.0.1:0"],
    );
    let direccion = a.direccion.to_string();
    let p = Servicio::arrancar(
        env!("CARGO_BIN_EXE_prestamos"),
        &[&datos, "127.0.0.1:0", &direccion],
    );
    p.pedir(json!({ "orden": "alta", "socio": 1 }));
    p.pedir(json!({ "orden": "prestar", "socio": 1, "isbn": ISBN }));
    esperar_hasta(|| avisos(&a) == 1);

    drop(a);
    let r = p.pedir(json!({ "orden": "renovar", "socio": 1, "isbn": ISBN }));
    assert!(r["vence"].as_u64().is_some(), "sigue atendiendo: {r}");

    // Al volver, recibe lo que se perdió. Una vez.
    let a = Servicio::arrancar(env!("CARGO_BIN_EXE_avisos"), &[&datos_avisos, &direccion]);
    esperar_hasta(|| avisos(&a) == 2);
}

#[test]
fn las_peticiones_absurdas_no_lo_tiran() {
    let c = Carpeta::nueva("absurdo");
    let b = Servicio::arrancar(
        env!("CARGO_BIN_EXE_biblioteca"),
        &[&c.ruta("datos"), "127.0.0.1:0"],
    );
    for peticion in [
        json!(null),
        json!([1, 2]),
        json!({ "orden": "prestar" }),
        json!({ "orden": "prestar", "socio": -1 }),
        json!({ "orden": "prestar", "socio": 1, "isbn": "123" }),
        json!({ "orden": "volar", "socio": 1 }),
        json!({ "orden": "devolver", "socio": 1, "isbn": ISBN }),
    ] {
        assert!(b.pedir(peticion.clone())["error"].is_string(), "{peticion}");
    }
    assert_eq!(
        b.pedir(json!({ "orden": "alta", "socio": 1 })),
        json!({ "ok": true })
    );
}
