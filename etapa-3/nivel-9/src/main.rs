use anyhow::{Context, Result};
use clap::Parser;
use cola::{Cola, Ejecutor, Fallo, Reglas, Trabajo};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::signal::ctrl_c;
use tokio::time::sleep;

/// Envía correos de mentira. Se para con Ctrl+C sin perder ninguno
#[derive(Parser)]
struct Opciones {
    /// Correos nuevos que se encargan
    #[arg(default_value_t = 0)]
    correos: u32,
    /// Dónde se guardan los que queden pendientes
    #[arg(long, default_value = "pendientes.json")]
    archivo: PathBuf,
}

/// Un servidor de correo simulado: lento y con días malos.
struct Correo;

impl Ejecutor for Correo {
    async fn ejecutar(&self, trabajo: &Trabajo) -> Result<(), Fallo> {
        sleep(Duration::from_millis(400)).await;
        match trabajo.id % 7 {
            3 if trabajo.intentos < 3 => Err(Fallo::Temporal("servidor ocupado".into())),
            5 => Err(Fallo::Definitivo("la dirección no existe".into())),
            _ => Ok(()),
        }
    }
}

fn cargar(archivo: &Path) -> Result<Vec<Trabajo>> {
    let texto = match fs::read_to_string(archivo) {
        Ok(texto) => texto,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e).with_context(|| format!("no se puede leer {}", archivo.display())),
    };
    serde_json::from_str(&texto)
        .with_context(|| format!("{} no es una lista de trabajos", archivo.display()))
}

fn guardar(archivo: &Path, pendientes: &[Trabajo]) -> Result<()> {
    let nuevo = archivo.with_extension("json.nuevo");
    fs::write(&nuevo, serde_json::to_string_pretty(pendientes)?)
        .and_then(|()| fs::rename(&nuevo, archivo))
        .with_context(|| format!("no se puede guardar {}", archivo.display()))
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_target(false)
        .init();
    let opciones = Opciones::parse();
    let pendientes = cargar(&opciones.archivo)?;
    println!("Pendientes de la otra vez: {}", pendientes.len());

    let cola = Cola::abrir(Correo, Reglas::default(), pendientes);
    let apagador = cola.apagador();
    tokio::spawn(async move {
        if ctrl_c().await.is_ok() {
            eprintln!("Apagando. Otra vez Ctrl+C para salir sin guardar");
            apagador.cancel();
        }
        if ctrl_c().await.is_ok() {
            std::process::exit(130);
        }
    });

    for n in 0..opciones.correos {
        let prioridad = if n % 10 == 9 { 9 } else { 5 };
        if cola
            .encargar(&format!("correo {n}"), prioridad)
            .await
            .is_err()
        {
            eprintln!("Se han quedado sin encargar {}", opciones.correos - n);
            break;
        }
    }
    let informe = cola.terminar().await;
    guardar(&opciones.archivo, &informe.pendientes)?;
    println!(
        "{} hechos, {} perdidos, {} pendientes",
        informe.hechos.len(),
        informe.fallidos.len(),
        informe.pendientes.len()
    );
    Ok(())
}
