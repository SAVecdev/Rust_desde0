//! Mil clientes reintentan a la vez. ¿Cuántos llaman en el peor momento?

/// Números al azar repetibles.
struct Azar(u64);

impl Azar {
    fn menor_que(&mut self, tope: u64) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) % tope
    }
}

type Espera = fn(u32, &mut Azar) -> u64;

fn main() {
    let esperas: [(&str, Espera); 3] = [
        ("siempre 100 ms", |_, _| 100),
        ("doblando", |intento, _| 100 << intento),
        ("doblando, con azar", |intento, azar| {
            azar.menor_que(200 << intento)
        }),
    ];
    println!(
        "{:<20} {:>9} {:>16}",
        "espera", "llamadas", "peor milisegundo"
    );
    for (nombre, espera) in esperas {
        let mut azar = Azar(7);
        // El servicio falla durante 1000 ms y todos lo notan al principio.
        let mut por_ms = vec![0_u32; 10_000];
        for _ in 0..1000 {
            let (mut ahora, mut intento) = (0, 0);
            while ahora < 1000 {
                por_ms[ahora as usize] += 1;
                ahora += espera(intento, &mut azar).max(1);
                intento += 1;
            }
            por_ms[ahora as usize] += 1;
        }
        let total: u32 = por_ms.iter().sum();
        // El golpe inicial es inevitable. Interesa lo que viene después.
        let peor = por_ms[1..].iter().max().unwrap_or(&0);
        println!("{nombre:<20} {total:>9} {peor:>16}");
    }
}
