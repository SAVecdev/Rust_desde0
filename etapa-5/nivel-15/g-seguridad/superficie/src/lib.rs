//! Señala los sitios de un proyecto por los que conviene empezar a mirar.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Una clase de sitio interesante: qué se busca y qué pregunta plantea.
pub struct Pista {
    pub nombre: &'static str,
    pub pregunta: &'static str,
    agujas: &'static [&'static str],
}

pub const PISTAS: &[Pista] = &[
    Pista {
        nombre: "código inseguro",
        pregunta: "¿Quién garantiza lo que el compilador no comprueba?",
        agujas: &[
            "unsafe ",
            "unsafe{",
            "_unchecked",
            "transmute",
            "extern \"C\"",
        ],
    },
    Pista {
        nombre: "otros programas",
        pregunta: "¿Puede alguien de fuera elegir qué se ejecuta?",
        agujas: &["Command::new", "process::Command"],
    },
    Pista {
        nombre: "archivos",
        pregunta: "¿De dónde sale la ruta?",
        agujas: &["fs::", "File::open", "File::create", "OpenOptions"],
    },
    Pista {
        nombre: "red",
        pregunta: "¿Con quién habla, y qué le cuenta?",
        agujas: &["TcpStream", "TcpListener", "UdpSocket", "reqwest", "ureq"],
    },
    Pista {
        nombre: "entorno",
        pregunta: "¿Lee secretos que no le hacen falta?",
        agujas: &["env::var", "env::vars"],
    },
    Pista {
        nombre: "puede caerse",
        pregunta: "¿Lo provoca un dato de fuera?",
        agujas: &[".unwrap()", ".expect(", "panic!(", "todo!("],
    },
    Pista {
        nombre: "memoria pedida",
        pregunta: "¿El tamaño lo dice un dato de fuera?",
        agujas: &["with_capacity(", ".reserve(", "vec![0"],
    },
];

pub struct Hallazgo {
    pub pista: usize,
    pub archivo: PathBuf,
    pub linea: usize,
    pub texto: String,
}

#[derive(Default)]
pub struct Informe {
    pub hallazgos: Vec<Hallazgo>,
    pub lineas: usize,
    /// Código que se ejecuta al compilar, antes de usar nada.
    pub al_compilar: Vec<String>,
}

pub fn revisar(raiz: &Path) -> io::Result<Informe> {
    let mut informe = Informe::default();
    if raiz.join("build.rs").exists() {
        informe.al_compilar.push("build.rs".into());
    }
    if let Ok(manifiesto) = fs::read_to_string(raiz.join("Cargo.toml"))
        && manifiesto
            .lines()
            .any(|l| l.replace(' ', "") == "proc-macro=true")
    {
        informe.al_compilar.push("macros de procedimiento".into());
    }
    let mut pendientes = vec![raiz.to_path_buf()];
    while let Some(carpeta) = pendientes.pop() {
        for entrada in fs::read_dir(carpeta)? {
            let entrada = entrada?;
            let (ruta, clase) = (entrada.path(), entrada.file_type()?);
            // Los enlaces no se siguen: podrían sacarnos del proyecto.
            if clase.is_dir() && entrada.file_name() != "target" {
                pendientes.push(ruta);
            } else if clase.is_file() && ruta.extension().is_some_and(|e| e == "rs") {
                let texto = String::from_utf8_lossy(&fs::read(&ruta)?).into_owned();
                let corta = ruta.strip_prefix(raiz).unwrap_or(&ruta);
                mirar(corta, &texto, &mut informe);
            }
        }
    }
    informe
        .hallazgos
        .sort_by(|a, b| (a.pista, &a.archivo, a.linea).cmp(&(b.pista, &b.archivo, b.linea)));
    Ok(informe)
}

fn mirar(archivo: &Path, texto: &str, informe: &mut Informe) {
    for (i, linea) in texto.lines().enumerate() {
        let codigo = linea.split("//").next().unwrap_or("").trim();
        if codigo.is_empty() {
            continue;
        }
        informe.lineas += 1;
        for (pista, p) in PISTAS.iter().enumerate() {
            if p.agujas.iter().any(|a| codigo.contains(a)) {
                informe.hallazgos.push(Hallazgo {
                    pista,
                    archivo: archivo.to_path_buf(),
                    linea: i + 1,
                    texto: codigo.to_string(),
                });
            }
        }
    }
}
