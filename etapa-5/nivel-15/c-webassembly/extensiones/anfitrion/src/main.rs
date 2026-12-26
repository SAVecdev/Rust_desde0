//! Carga extensiones ajenas y las usa sin fiarse de ellas.

use std::path::Path;
use std::process::ExitCode;
use wasmtime::component::{Component, HasSelf, Linker, ResourceTable, bindgen};
use wasmtime::{Config, Engine, Result, Store, StoreLimits, StoreLimitsBuilder, Trap};
use wasmtime_wasi::{WasiCtx, WasiCtxView, WasiView};

bindgen!({ path: "../wit", world: "extension" });

/// Lo que recordamos de cada extensión mientras trabaja.
struct Estado {
    nombre: String,
    limites: StoreLimits,
    wasi: WasiCtx,
    tabla: ResourceTable,
}

impl libro::extensiones::diario::Host for Estado {
    fn anotar(&mut self, texto: String) {
        println!("  [{}] {texto}", self.nombre);
    }
}

impl WasiView for Estado {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.tabla,
        }
    }
}

/// Instrucciones que puede gastar cada llamada, más o menos.
const COMBUSTIBLE: u64 = 50_000_000;
const MEMORIA: usize = 16 << 20;

struct Taller {
    motor: Engine,
    enlazador: Linker<Estado>,
}

impl Taller {
    fn nuevo() -> Result<Self> {
        let mut config = Config::new();
        config.consume_fuel(true);
        let motor = Engine::new(&config)?;
        let mut enlazador = Linker::new(&motor);
        wasmtime_wasi::p2::add_to_linker_sync(&mut enlazador)?;
        Extension::add_to_linker::<_, HasSelf<_>>(&mut enlazador, |e| e)?;
        Ok(Self { motor, enlazador })
    }

    /// Cada llamada estrena memoria: nada de lo que haga una dura hasta la siguiente.
    fn usar(
        &self,
        componente: &Component,
        nombre: &str,
        texto: &str,
    ) -> Result<std::result::Result<String, String>> {
        let estado = Estado {
            nombre: nombre.to_string(),
            limites: StoreLimitsBuilder::new().memory_size(MEMORIA).build(),
            wasi: WasiCtx::builder().build(), // ni archivos, ni red, ni variables
            tabla: ResourceTable::new(),
        };
        let mut almacen = Store::new(&self.motor, estado);
        almacen.limiter(|e| &mut e.limites);
        almacen.set_fuel(COMBUSTIBLE)?;
        let extension = Extension::instantiate(&mut almacen, componente, &self.enlazador)?;
        extension.call_transformar(&mut almacen, texto)
    }
}

fn main() -> ExitCode {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let [ruta, textos @ ..] = argumentos.as_slice() else {
        eprintln!("uso: anfitrion EXTENSION.wasm TEXTO…");
        return ExitCode::from(2);
    };
    match atender(Path::new(ruta), textos) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn atender(ruta: &Path, textos: &[String]) -> Result<()> {
    let taller = Taller::nuevo()?;
    let componente = Component::from_file(&taller.motor, ruta)?;
    let nombre = ruta.file_stem().unwrap_or_default().to_string_lossy();
    for texto in textos {
        match taller.usar(&componente, &nombre, texto) {
            Ok(Ok(resultado)) => println!("{texto:?} → {resultado}"),
            Ok(Err(motivo)) => println!("{texto:?} → la extensión se niega: {motivo}"),
            Err(e) => match e.downcast_ref::<Trap>() {
                Some(Trap::OutOfFuel) => println!("{texto:?} → parada: gastó todo su combustible"),
                Some(t) => println!("{texto:?} → la extensión ha fallado: {t}"),
                None => return Err(e),
            },
        }
    }
    Ok(())
}
