use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use gastos::{Dinero, Fecha, Gasto, Mes, cargar, guardar};
use std::path::PathBuf;

/// Apunta gastos y mira en qué se va el dinero.
#[derive(Parser)]
#[command(version)]
struct Opciones {
    /// Archivo donde se guardan los gastos
    #[arg(long, env = "GASTOS_ARCHIVO", default_value = "gastos.json")]
    archivo: PathBuf,

    #[command(subcommand)]
    orden: Orden,
}

#[derive(Subcommand)]
enum Orden {
    /// Apunta un gasto nuevo
    Anadir {
        /// Importe, como 12 o 12,50
        importe: Dinero,
        /// Categoría, como comida o transporte
        categoria: String,
        /// Texto libre
        #[arg(default_value = "")]
        nota: String,
        /// Día del gasto, como 2026-12-26
        #[arg(long)]
        fecha: Fecha,
    },
    /// Muestra los gastos
    Lista(Filtro),
    /// Suma los gastos por categoría
    Resumen(Filtro),
    /// Borra un gasto por su número
    Borrar {
        /// Número que aparece en la lista
        id: u32,
    },
}

#[derive(Args)]
struct Filtro {
    /// Solo un mes, como 2026-12
    #[arg(long)]
    mes: Option<Mes>,
    /// Solo una categoría
    #[arg(long)]
    categoria: Option<String>,
}

impl Filtro {
    fn acepta(&self, g: &Gasto) -> bool {
        self.mes.is_none_or(|m| g.fecha.mes() == m)
            && self
                .categoria
                .as_ref()
                .is_none_or(|c| g.categoria == c.trim().to_lowercase())
    }
}

fn main() -> Result<()> {
    let opciones = Opciones::parse();
    let mut cuaderno = cargar(&opciones.archivo)?;

    match opciones.orden {
        Orden::Anadir {
            importe,
            categoria,
            nota,
            fecha,
        } => {
            let id = cuaderno
                .anadir(fecha, importe, &categoria, &nota)
                .context("no se ha apuntado el gasto")?;
            guardar(&opciones.archivo, &cuaderno)?;
            println!("Apuntado con el número {id}");
        }
        Orden::Lista(filtro) => {
            for g in cuaderno.gastos().iter().filter(|g| filtro.acepta(g)) {
                println!(
                    "{:>4}  {}  {:>12}  {:<12} {}",
                    g.id, g.fecha, g.importe, g.categoria, g.nota
                );
            }
        }
        Orden::Resumen(filtro) => {
            for (categoria, total) in cuaderno.resumen(|g| filtro.acepta(g)) {
                println!("{categoria:<12} {total:>12}");
            }
            let total = cuaderno.total(|g| filtro.acepta(g));
            println!("{:<12} {total:>12}", "TOTAL");
        }
        Orden::Borrar { id } => {
            let g = cuaderno.borrar(id)?;
            guardar(&opciones.archivo, &cuaderno)?;
            println!("Borrado: {} de {} ({})", g.importe, g.categoria, g.fecha);
        }
    }
    Ok(())
}
