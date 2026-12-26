use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

// Aquí solo interesan los tipos, así que nadie lee los campos.
#[allow(dead_code)]
struct Ficha {
    nombre: String,
    visitas: Vec<u32>,
}

#[allow(dead_code)]
struct Tablero {
    notas: Arc<Mutex<RefCell<Vec<String>>>>,
}

fn se_puede_enviar<T: Send>() -> &'static str {
    std::any::type_name::<T>()
}

fn se_puede_compartir<T: Sync>() -> &'static str {
    std::any::type_name::<T>()
}

fn main() {
    println!("enviar:    {}", se_puede_enviar::<Ficha>());
    println!("compartir: {}", se_puede_compartir::<Ficha>());
    println!("enviar:    {}", se_puede_enviar::<RefCell<u32>>());
    println!("compartir: {}", se_puede_compartir::<Tablero>());
    // se_puede_enviar::<Rc<u32>>();
    // se_puede_compartir::<RefCell<u32>>();
    let _ = Rc::new(0);
}
