use std::{env, fs, path::PathBuf};

fn main() {
    // El enlazador busca memory.x en las carpetas que se le indiquen.
    let salida = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo define OUT_DIR"));
    fs::copy("memory.x", salida.join("memory.x")).expect("no se pudo copiar memory.x");
    println!("cargo::rustc-link-search={}", salida.display());
    println!("cargo::rerun-if-changed=memory.x");
}
