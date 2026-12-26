use almacen::disco::{Disco, DiscoDePrueba};

/// Guarda los dos saldos, uno detrás de otro. Sin ningún cuidado.
fn traspaso(disco: &mut DiscoDePrueba) -> std::io::Result<()> {
    disco.reemplazar("ana", b"0")?;
    disco.reemplazar("luis", b"100")
}

fn main() -> std::io::Result<()> {
    for corte in 1..=3 {
        let mut disco = DiscoDePrueba::nuevo();
        disco.reemplazar("ana", b"100")?;
        disco.reemplazar("luis", b"0")?;
        disco.cortar_en(corte);
        let resultado = traspaso(&mut disco);
        disco.encender(0);
        let ver = |n: &str| {
            disco
                .leer(n)
                .map(|b| String::from_utf8_lossy(&b).into_owned())
        };
        println!(
            "corte {corte}: ana {}, luis {}, {resultado:?}",
            ver("ana")?,
            ver("luis")?
        );
    }
    Ok(())
}
