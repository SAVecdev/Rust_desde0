//! Tres copias de un dato y una red que se parte. Sin red de verdad: siempre
//! da lo mismo.

/// Una copia guarda el valor y su versión. Gana la versión mayor.
#[derive(Clone, Copy, Default)]
struct Copia {
    version: u64,
    valor: u32,
}

struct Grupo {
    copias: [Copia; 3],
    /// A qué lado de la partición está cada una.
    lado: [u8; 3],
    /// Cuántas deben responder para leer y para escribir.
    leer: usize,
    escribir: usize,
}

impl Grupo {
    fn nuevo(leer: usize, escribir: usize) -> Self {
        Self {
            copias: Default::default(),
            lado: [0; 3],
            leer,
            escribir,
        }
    }

    /// Las que puede alcanzar un cliente conectado a la copia `desde`.
    fn alcance(&self, desde: usize) -> Vec<usize> {
        (0..3)
            .filter(|i| self.lado[*i] == self.lado[desde])
            .collect()
    }

    fn leer(&self, desde: usize) -> Option<u32> {
        let visibles = self.alcance(desde);
        // Se pregunta a las justas, empezando por la propia.
        let mut elegidas = vec![desde];
        elegidas.extend(visibles.into_iter().filter(|i| *i != desde));
        let elegidas = elegidas.get(..self.leer)?;
        elegidas
            .iter()
            .map(|i| self.copias[*i])
            .max_by_key(|c| c.version)
            .map(|c| c.valor)
    }

    fn escribir(&mut self, desde: usize, valor: u32) -> bool {
        let visibles = self.alcance(desde);
        if visibles.len() < self.escribir {
            return false;
        }
        let version = 1 + visibles
            .iter()
            .map(|i| self.copias[*i].version)
            .max()
            .unwrap_or(0);
        for i in visibles {
            self.copias[i] = Copia { version, valor };
        }
        true
    }
}

fn main() {
    for (leer, escribir) in [(1, 1), (2, 2)] {
        println!("== leer de {leer}, escribir en {escribir}");
        let mut g = Grupo::nuevo(leer, escribir);
        println!("todas unidas, escribir 10: {}", g.escribir(0, 10));

        // La copia 2 se queda sola.
        g.lado = [0, 0, 1];
        println!("la mayoría escribe 20:     {}", g.escribir(0, 20));
        println!("la aislada escribe 99:     {}", g.escribir(2, 99));
        println!("lee la mayoría: {:?}", g.leer(0));
        println!("lee la aislada: {:?}", g.leer(2));

        g.lado = [0; 3];
        println!(
            "al volver la red, 0 y 2 leen: {:?} y {:?}",
            g.leer(0),
            g.leer(2)
        );
    }
}
