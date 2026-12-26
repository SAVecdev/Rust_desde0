fn main() {
    let lote = 300_u16;
    let ampliado = u32::from(lote);
    let exacto = u8::try_from(lote);
    println!("Ampliado {ampliado}, cabe: {}", exacto.is_ok());
    println!("Ocho bits bajos: {}", lote as u8);
    let max = u8::MAX;
    println!("Comprobado {:?}", max.checked_add(1));
    println!("Saturado {}", max.saturating_add(1));
    println!("Circular {}", max.wrapping_add(1));
    println!("Con indicador {:?}", max.overflowing_add(1));
}
