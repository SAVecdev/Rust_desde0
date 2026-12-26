fn main() {
    let ventas = [4_u32, 0, 7, 7];
    let mut total = 0_u64;
    let mut mejor = 0;
    for (i, &valor) in ventas.iter().enumerate() {
        total += u64::from(valor);
        if valor > ventas[mejor] {
            mejor = i;
        }
        println!("Día {}, total {total}, líder {}", i + 1, mejor + 1);
    }
    for n in (1..=3).rev() {
        println!("{n}");
    }
}
