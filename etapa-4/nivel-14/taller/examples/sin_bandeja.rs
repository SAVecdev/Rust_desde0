//! Guardar y avisar son dos pasos. ¿Qué pasa si el programa se cae en medio?

#[derive(Default)]
struct Mundo {
    guardados: u32,
    avisos: u32,
}

/// El programa se cae después de tantos pasos.
struct Corte(u32);

impl Corte {
    fn paso(&mut self) -> Option<()> {
        self.0 = self.0.checked_sub(1)?;
        Some(())
    }
}

fn guardar_y_avisar(m: &mut Mundo, corte: &mut Corte) -> Option<()> {
    corte.paso()?;
    m.guardados += 1;
    corte.paso()?;
    m.avisos += 1;
    Some(())
}

fn avisar_y_guardar(m: &mut Mundo, corte: &mut Corte) -> Option<()> {
    corte.paso()?;
    m.avisos += 1;
    corte.paso()?;
    m.guardados += 1;
    Some(())
}

/// La bandeja se guarda en el mismo paso que el cambio.
fn con_bandeja(m: &mut Mundo, corte: &mut Corte) -> Option<()> {
    corte.paso()?;
    m.guardados += 1;
    let mut bandeja = 1;
    // Al arrancar de nuevo se reparte lo pendiente, así que un corte aquí
    // solo retrasa el aviso.
    while bandeja > 0 {
        let _ = corte.paso();
        m.avisos += 1;
        bandeja -= 1;
    }
    Some(())
}

type Metodo = fn(&mut Mundo, &mut Corte) -> Option<()>;

fn main() {
    let metodos: [(&str, Metodo); 3] = [
        ("guardar y avisar", guardar_y_avisar),
        ("avisar y guardar", avisar_y_guardar),
        ("con bandeja", con_bandeja),
    ];
    for (nombre, metodo) in metodos {
        print!("{nombre:<18}");
        for pasos in 0..=2 {
            let mut m = Mundo::default();
            metodo(&mut m, &mut Corte(pasos));
            print!("  corte tras {pasos}: {}/{}", m.guardados, m.avisos);
        }
        println!();
    }
}
