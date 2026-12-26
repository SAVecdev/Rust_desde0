fn main() {
    // Sin esto, Cargo no se entera de que hay una migración nueva.
    println!("cargo:rerun-if-changed=migraciones");
}
