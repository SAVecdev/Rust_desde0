//! Usa `concha` como lo haría una persona, con un guion por la entrada.

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

struct Resultado {
    salida: String,
    avisos: String,
    codigo: Option<i32>,
}

/// Una carpeta propia para cada prueba, que se borra al terminar.
struct Carpeta(PathBuf);

impl Carpeta {
    fn nueva(nombre: &str) -> Self {
        let ruta = std::env::temp_dir().join(format!("concha-{}-{nombre}", std::process::id()));
        fs::create_dir_all(&ruta).unwrap();
        Self(ruta)
    }

    /// En el guion, `U` al principio de una orden es el programa `utiles`.
    fn ejecutar(&self, guion: &str) -> Resultado {
        let utiles = format!("\"{}\"", env!("CARGO_BIN_EXE_utiles"));
        let guion = guion.replace("U ", &format!("{utiles} "));
        let mut hijo = Command::new(env!("CARGO_BIN_EXE_concha"))
            .current_dir(&self.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        hijo.stdin
            .take()
            .unwrap()
            .write_all(guion.as_bytes())
            .unwrap();
        let fin = hijo.wait_with_output().unwrap();
        let texto = |b: Vec<u8>| String::from_utf8(b).unwrap().replace("\r\n", "\n");
        Resultado {
            salida: texto(fin.stdout),
            avisos: texto(fin.stderr),
            codigo: fin.status.code(),
        }
    }
}

impl Drop for Carpeta {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn una_tuberia_de_tres() {
    let r = Carpeta::nueva("tres").ejecutar("U eco hola mundo | U mayusculas | U contar\n");
    assert_eq!((r.salida.as_str(), r.codigo), ("1\n", Some(0)));
}

#[test]
fn mucho_texto_no_se_atasca() {
    let r = Carpeta::nueva("mucho").ejecutar("U numeros 200000 | U mayusculas | U contar\n");
    assert_eq!(r.salida, "200000\n");
}

#[test]
fn redirige_y_anade() {
    let c = Carpeta::nueva("redirige");
    let r = c.ejecutar(
        "U eco uno > \"mis notas.txt\"\nU eco dos >> \"mis notas.txt\"\nU mayusculas < \"mis notas.txt\"\n",
    );
    assert_eq!(r.salida, "UNO\nDOS\n");
}

#[test]
fn el_codigo_es_el_de_la_ultima() {
    let c = Carpeta::nueva("codigo");
    assert_eq!(c.ejecutar("U fallar 7\n").codigo, Some(7));
    assert_eq!(c.ejecutar("U fallar 7 | U eco bien\n").codigo, Some(0));
    assert_eq!(
        c.ejecutar("U fallar 7\nsalir 3\nU eco no\n").codigo,
        Some(3)
    );
}

#[test]
fn un_error_no_termina_la_sesion() {
    let r = Carpeta::nueva("error").ejecutar("nada-de-nada\nU eco \"sin cerrar\nU eco sigo\n");
    assert_eq!(r.salida, "sigo\n");
    assert!(r.avisos.contains("no encuentro el programa `nada-de-nada`"));
    assert!(r.avisos.contains("falta cerrar una comilla"));
}

#[test]
fn si_falta_un_programa_se_recogen_los_demas() {
    let antes = Instant::now();
    let r = Carpeta::nueva("falta").ejecutar("U dormir 20000 | nada-de-nada\n");
    assert_eq!(r.codigo, Some(2));
    assert!(antes.elapsed() < Duration::from_secs(10));
}

#[test]
fn las_tareas_van_por_su_cuenta() {
    let r = Carpeta::nueva("tareas").ejecutar(
        "U dormir 20000 &\nU fallar 4 &\ntareas\nesperar 2\nmatar 1\ntareas\nesperar 1\n",
    );
    assert!(r.salida.contains("[1] "), "{}", r.salida);
    assert!(r.avisos.contains("no hay ninguna tarea 1"));
}

#[test]
fn cambiar_de_carpeta_afecta_a_lo_siguiente() {
    let c = Carpeta::nueva("ir");
    fs::create_dir(c.0.join("dentro")).unwrap();
    c.ejecutar("ir dentro\nU eco aquí > nota.txt\n");
    assert!(c.0.join("dentro").join("nota.txt").exists());
}
