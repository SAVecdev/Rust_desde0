mod reglas {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Cantidad(u32);

    impl Cantidad {
        pub const MAXIMO: u32 = 1000;

        pub fn nueva(n: u32) -> Result<Self, String> {
            if n == 0 || n > Self::MAXIMO {
                return Err(format!("{n} no está entre 1 y {}", Self::MAXIMO));
            }
            Ok(Self(n))
        }

        pub fn valor(self) -> u32 {
            self.0
        }
    }
}

use reglas::Cantidad;

fn preparar(c: Cantidad) -> String {
    format!("Preparando {} unidades", c.valor())
}

fn main() {
    for n in [30, 0, 5000] {
        match Cantidad::nueva(n) {
            Ok(c) => println!("{}", preparar(c)),
            Err(motivo) => println!("{motivo}"),
        }
    }
}
