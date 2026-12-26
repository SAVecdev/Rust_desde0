fn main() {
    println!("arquitectura: {}", std::env::consts::ARCH);
    println!("sistema:      {}", std::env::consts::OS);
    println!("puntero:      {} bits", usize::BITS);
    println!(
        "orden:        {}",
        if cfg!(target_endian = "little") {
            "little"
        } else {
            "big"
        }
    );
    let caso = cfg_select! {
        windows => "barra invertida y \\r\\n",
        unix => "barra y \\n",
        _ => "quién sabe",
    };
    println!("costumbres:   {caso}");
    println!("comprobaciones: {}", cfg!(debug_assertions));
}
