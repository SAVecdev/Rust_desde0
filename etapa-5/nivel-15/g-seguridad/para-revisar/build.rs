// Material de práctica. No hace nada malo, pero enseña lo que podría hacer.
fn main() {
    let variables = std::env::vars().count();
    println!("cargo::warning=al compilarme he podido leer {variables} variables de entorno");
}
