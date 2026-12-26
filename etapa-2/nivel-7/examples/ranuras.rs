use slotmap::{SecondaryMap, SlotMap, new_key_type};

new_key_type! { struct Jugador; }

fn main() {
    let mut nombres: SlotMap<Jugador, &str> = SlotMap::with_key();
    let ana = nombres.insert("Ana");
    let bruno = nombres.insert("Bruno");

    let mut puntos: SecondaryMap<Jugador, u32> = SecondaryMap::new();
    puntos.insert(ana, 10);
    puntos.insert(bruno, 25);

    nombres.remove(ana);
    let dora = nombres.insert("Dora");
    println!("{:?} {:?}", nombres.get(ana), nombres.get(dora));
    println!("{:?} {:?}", puntos.get(bruno), puntos.get(dora));
}
