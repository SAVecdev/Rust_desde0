mod tienda {
    pub mod caja {
        pub struct Ticket {
            pub(crate) numero: u32,
            total: u32,
        }

        impl Ticket {
            pub fn nuevo(numero: u32, total: u32) -> Self {
                Self { numero, total }
            }

            pub(super) fn total(&self) -> u32 {
                self.total
            }
        }
    }

    pub fn resumen(t: &caja::Ticket) -> String {
        format!("ticket {} por {}", t.numero, t.total())
    }
}

use tienda::caja::Ticket;

fn main() {
    let t = Ticket::nuevo(7, 1250);
    println!("{}", tienda::resumen(&t));
    println!("{}", t.numero);
}
