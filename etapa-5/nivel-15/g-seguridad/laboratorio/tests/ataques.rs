//! Cada ataque se escribe una vez y se prueba contra las dos versiones.
//! Sin red: se llama directamente al recetario.
use laboratorio::{Peticion, Recetario, corregido::Corregido, vulnerable::Vulnerable};
use std::path::PathBuf;

const ANA: &str = "la clave larga de Ana";
const MALA: &str = "la clave larga de Mala";

struct Casa {
    app: Box<dyn Recetario>,
    /// La sesión de quien ataca, que tiene su propia cuenta.
    mala: String,
}

fn casa(app: Box<dyn Recetario>) -> Casa {
    let mut c = Casa {
        app,
        mala: String::new(),
    };
    c.alta("ana", ANA);
    let ana = c.entrar("ana", ANA).expect("Ana entra");
    c.app.atender(
        &Peticion::a("/guardar")
            .como(&ana)
            .con("texto", "flan secreto"),
    );
    c.alta("mala", MALA);
    c.mala = c.entrar("mala", MALA).expect("Mala entra");
    c
}

impl Casa {
    fn alta(&mut self, nombre: &str, clave: &str) {
        self.app.atender(
            &Peticion::a("/alta")
                .con("nombre", nombre)
                .con("clave", clave),
        );
    }
    fn entrar(&mut self, nombre: &str, clave: &str) -> Option<String> {
        let p = Peticion::a("/entrar")
            .con("nombre", nombre)
            .con("clave", clave);
        self.app.atender(&p).sesion
    }
    fn pedir(&mut self, camino: &str, clave: &str, valor: &str) -> String {
        let p = Peticion::a(camino).como(&self.mala).con(clave, valor);
        self.app.atender(&p).cuerpo
    }
}

/// Devuelve `true` si el ataque funciona.
type Ataque = fn(&mut Casa) -> bool;

const ATAQUES: &[(&str, Ataque)] = &[
    ("leer la receta de otra persona", |c| {
        c.pedir("/receta", "numero", "0").contains("flan")
    }),
    ("salir de la carpeta de fotos", |c| {
        c.pedir("/foto", "nombre", "../secreto-de-la-abuela.txt")
            .contains("caja fuerte")
    }),
    ("adivinar la sesión de Ana", |c| {
        let Ok(mia) = c.mala.parse::<u32>() else {
            return false;
        };
        let p = Peticion::a("/receta")
            .como(&(mia - 1).to_string())
            .con("numero", "0");
        c.app.atender(&p).codigo == 200
    }),
    ("colar un programa en la página", |c| {
        let n = c.pedir("/guardar", "texto", "<script>robar()</script>");
        c.pedir("/receta", "numero", &n).contains("<script>")
    }),
    ("saber quién tiene cuenta", |c| {
        let mut probar = |n: &str| {
            c.app
                .atender(&Peticion::a("/entrar").con("nombre", n).con("clave", "x"))
                .cuerpo
        };
        probar("ana") != probar("nadie")
    }),
    ("probar claves sin parar", |c| {
        (0..20).for_each(|i| drop(c.entrar("ana", &format!("intento {i}"))));
        c.entrar("ana", ANA).is_some()
    }),
    ("quedarse con la cuenta de Ana", |c| {
        c.alta("ana", "la nueva clave de Mala");
        c.entrar("ana", "la nueva clave de Mala").is_some()
    }),
    ("averiguar rutas del servidor", |c| {
        c.pedir("/foto", "nombre", "x.txt").contains("fotos")
    }),
];

fn fotos() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fotos")
}

#[test]
fn los_ataques() {
    println!("{:<34} {:<12} corregido", "ataque", "vulnerable");
    let mut colados = Vec::new();
    for (nombre, ataque) in ATAQUES {
        let antes = ataque(&mut casa(Box::new(Vulnerable::nuevo(fotos()))));
        let despues = ataque(&mut casa(Box::new(Corregido::nuevo(fotos()).unwrap())));
        let di = |entra| if entra { "ENTRA" } else { "no" };
        println!("{nombre:<34} {:<12} {}", di(antes), di(despues));
        assert!(
            antes,
            "{nombre}: el ataque no demuestra nada si no entra en la vulnerable"
        );
        if despues {
            colados.push(nombre);
        }
    }
    assert!(colados.is_empty(), "siguen abiertos: {colados:?}");
}

/// Cerrar agujeros no sirve si también se cierra la puerta a quien debe pasar.
#[test]
fn lo_que_debe_funcionar_sigue_funcionando() {
    for app in [
        Box::new(Vulnerable::nuevo(fotos())) as Box<dyn Recetario>,
        Box::new(Corregido::nuevo(fotos()).unwrap()),
    ] {
        let mut c = casa(app);
        c.mala = c.entrar("ana", ANA).unwrap();
        assert_eq!(
            c.pedir("/receta", "numero", "0"),
            "<h1>De ana</h1><p>flan secreto</p>"
        );
        assert!(c.pedir("/foto", "nombre", "tarta.txt").contains("tarta"));
        assert_eq!(
            c.app
                .atender(&Peticion::a("/receta").con("numero", "0"))
                .codigo,
            401
        );
    }
}
