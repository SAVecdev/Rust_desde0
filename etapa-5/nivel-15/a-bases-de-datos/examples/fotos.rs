use almacen::base::{Base, ErrorBase};
use almacen::disco::DiscoDePrueba;

fn main() -> Result<(), ErrorBase> {
    let base = Base::abrir(DiscoDePrueba::nuevo(), 1 << 20)?;
    let mut tx = base.empezar();
    tx.poner("ana", "100");
    tx.poner("luis", "0");
    println!("versión {}", tx.confirmar()?);

    let informe = base.empezar(); // foto de la versión 1
    let mut traspaso = base.empezar();
    traspaso.poner("ana", "0");
    traspaso.poner("luis", "100");
    println!("versión {}", traspaso.confirmar()?);

    let ver = |v: Option<Vec<u8>>| String::from_utf8_lossy(&v.unwrap_or_default()).into_owned();
    println!(
        "informe: {} y {}",
        ver(informe.leer("ana")?),
        ver(informe.leer("luis")?)
    );
    let ahora = base.empezar();
    println!(
        "ahora:   {} y {}",
        ver(ahora.leer("ana")?),
        ver(ahora.leer("luis")?)
    );
    Ok(())
}
