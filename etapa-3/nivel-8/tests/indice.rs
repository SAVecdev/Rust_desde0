use indice::{Indice, indexar, indexar_en_orden, listar};
use proptest::prelude::*;
use std::fs;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

/// Una carpeta temporal que se borra sola.
struct Carpeta(PathBuf);

impl Carpeta {
    fn nueva(nombre: &str) -> Self {
        let ruta = std::env::temp_dir().join(format!("indice-{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&ruta);
        fs::create_dir_all(&ruta).unwrap();
        Self(ruta)
    }

    fn escribir(&self, nombre: &str, contenido: impl AsRef<[u8]>) {
        let ruta = self.0.join(nombre);
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        fs::write(ruta, contenido).unwrap();
    }
}

impl Drop for Carpeta {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn hilos(n: usize) -> NonZeroUsize {
    NonZeroUsize::new(n).unwrap()
}

#[test]
fn lista_en_orden_y_se_salta_lo_que_no_toca() {
    let c = Carpeta::nueva("listar");
    for nombre in [
        "b.md",
        "a.md",
        "sub/c.md",
        "nota.txt",
        "target/d.md",
        ".git/e.md",
    ] {
        c.escribir(nombre, "hola");
    }
    let nombres: Vec<_> = listar(&c.0, "md")
        .unwrap()
        .iter()
        .map(|r| r.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(nombres, ["a.md", "b.md", "c.md"]);
}

#[test]
fn con_muchos_hilos_sale_lo_mismo_que_con_uno() {
    let c = Carpeta::nueva("iguales");
    for i in 0..200 {
        c.escribir(
            &format!("{i}.md"),
            format!("gato {i} {}", "perro ".repeat(i)),
        );
    }
    let archivos = listar(&c.0, "md").unwrap();
    let uno = indexar_en_orden(&archivos);
    for n in [1, 2, 3, 8, 300] {
        let varios = indexar(&archivos, hilos(n), &AtomicBool::new(false));
        assert_eq!(varios.indice, uno.indice, "con {n} hilos");
        assert_eq!(varios.vistos, 200);
    }
}

#[test]
fn un_archivo_ilegible_no_estropea_los_demas() {
    let c = Carpeta::nueva("ilegible");
    c.escribir("a.md", "gato");
    c.escribir("b.md", [0xFF, 0xFE, 0x00]);
    c.escribir("c.md", "gato");
    let mut archivos = listar(&c.0, "md").unwrap();
    archivos.push(c.0.join("no-existe.md"));
    let informe = indexar(&archivos, hilos(4), &AtomicBool::new(false));
    let malos: Vec<usize> = informe.fallos.iter().map(|(n, _)| *n).collect();
    assert_eq!(malos, [1, 3]);
    assert_eq!(informe.indice.buscar("gato"), [(0, 1), (2, 1)]);
}

#[test]
fn si_ya_se_ha_pedido_parar_no_empieza_nada() {
    let c = Carpeta::nueva("parar");
    c.escribir("a.md", "gato");
    let archivos = listar(&c.0, "md").unwrap();
    let informe = indexar(&archivos, hilos(4), &AtomicBool::new(true));
    assert_eq!(informe.vistos, 0);
    assert_eq!(informe.indice, Indice::default());
}

proptest! {
    #[test]
    fn unir_no_depende_de_donde_se_corte(
        textos in prop::collection::vec("[a-c ]{0,12}", 0..12),
        corte in 0_usize..12,
    ) {
        let hacer = |rango: &[(usize, &String)]| {
            let mut i = Indice::default();
            for (n, t) in rango {
                i.anadir(*n, t);
            }
            i
        };
        let todos: Vec<_> = textos.iter().enumerate().collect();
        let (a, b) = todos.split_at(corte.min(todos.len()));
        let mut al_reves = hacer(b);
        al_reves.unir(hacer(a));
        prop_assert_eq!(al_reves, hacer(&todos));
    }
}
