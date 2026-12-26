//! Carga el programa en el núcleo, lo engancha y muestra lo que cuenta.
//!
//! Uso: vigia ARCHIVO_DEL_PROGRAMA SEGUNDOS

use aya::Ebpf;
use aya::maps::{Array, RingBuf};
use aya::programs::TracePoint;
use std::error::Error;
use std::time::{Duration, Instant};

mod suceso;
use suceso::Suceso;

fn texto(bytes: &[u8]) -> String {
    let fin = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..fin]).into_owned()
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let (Some(ruta), Some(segundos)) = (args.next(), args.next()) else {
        return Err("uso: vigia ARCHIVO_DEL_PROGRAMA SEGUNDOS".into());
    };
    let fin = Instant::now() + Duration::from_secs(segundos.parse()?);

    let mut bpf = Ebpf::load(&std::fs::read(ruta)?)?;
    let programa: &mut TracePoint = bpf
        .program_mut("al_abrir")
        .ok_or("falta el programa al_abrir")?
        .try_into()?;
    programa.load()?; // aquí el verificador lo acepta o lo rechaza
    programa.attach("syscalls", "sys_enter_openat")?;
    println!("vigilando");

    let mut buzon = RingBuf::try_from(bpf.take_map("SUCESOS").ok_or("falta SUCESOS")?)?;
    let perdidos: Array<_, u64> =
        Array::try_from(bpf.take_map("PERDIDOS").ok_or("falta PERDIDOS")?)?;
    let yo = std::process::id();
    while Instant::now() < fin {
        while let Some(datos) = buzon.next() {
            if datos.len() < size_of::<Suceso>() {
                continue;
            }
            // SAFETY: hay bytes de sobra, y cualquier combinación de bytes es un `Suceso` válido.
            let s: Suceso = unsafe { datos.as_ptr().cast::<Suceso>().read_unaligned() };
            if s.pid != yo {
                println!("{:<8} {}", texto(&s.programa), texto(&s.archivo));
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    println!("perdidos: {}", perdidos.get(&0, 0)?);
    Ok(())
}
