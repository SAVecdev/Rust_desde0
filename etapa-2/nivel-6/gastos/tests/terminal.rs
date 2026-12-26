//! Prueba el programa como lo usaría una persona: desde fuera.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

/// Carpeta propia de cada prueba, que se borra al terminar.
struct Carpeta(PathBuf);

impl Carpeta {
    fn nueva(nombre: &str) -> Self {
        let ruta = std::env::temp_dir().join(format!("gastos-{}-{nombre}", std::process::id()));
        fs::create_dir_all(&ruta).unwrap();
        Self(ruta)
    }

    fn gastos(&self, argumentos: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_gastos"))
            .args(argumentos)
            .env("GASTOS_ARCHIVO", self.0.join("prueba.json"))
            .output()
            .unwrap()
    }
}

impl Drop for Carpeta {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn texto(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

#[test]
fn recuerda_entre_ejecuciones() {
    let c = Carpeta::nueva("recuerda");
    let uno = c.gastos(&["anadir", "12,50", "comida", "Pan", "--fecha", "2026-12-26"]);
    assert!(uno.status.success());
    assert_eq!(texto(&uno.stdout), "Apuntado con el número 1\n");
    c.gastos(&["anadir", "30", "transporte", "--fecha", "2026-11-02"]);

    let lista = texto(&c.gastos(&["lista", "--mes", "2026-12"]).stdout);
    assert!(lista.contains("12,50 €"));
    assert!(!lista.contains("transporte"));

    let resumen = texto(&c.gastos(&["resumen"]).stdout);
    assert!(
        resumen.ends_with("TOTAL             42,50 €\n"),
        "{resumen}"
    );
}

#[test]
fn los_errores_van_por_su_canal() {
    let c = Carpeta::nueva("errores");
    let salida = c.gastos(&["borrar", "7"]);
    assert_eq!(salida.status.code(), Some(1));
    assert!(salida.stdout.is_empty());
    assert!(texto(&salida.stderr).contains("no hay ningún gasto con el número 7"));
}

#[test]
fn un_uso_incorrecto_da_el_codigo_dos() {
    let c = Carpeta::nueva("uso");
    let salida = c.gastos(&["anadir", "mucho", "comida", "--fecha", "2026-12-26"]);
    assert_eq!(salida.status.code(), Some(2));
    assert!(texto(&salida.stderr).contains("no es un importe"));
}

#[test]
fn no_pisa_un_archivo_que_no_entiende() {
    let c = Carpeta::nueva("ajeno");
    let archivo = c.0.join("prueba.json");
    for contenido in ["esto no es JSON", r#"{"version": 99, "nuevo": true}"#] {
        fs::write(&archivo, contenido).unwrap();
        let salida = c.gastos(&["anadir", "5", "ocio", "--fecha", "2026-12-26"]);
        assert_eq!(salida.status.code(), Some(1));
        assert_eq!(fs::read_to_string(&archivo).unwrap(), contenido);
    }
}
