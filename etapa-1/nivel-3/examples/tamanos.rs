use std::mem::size_of_val;

fn main() {
    let edad: u8 = 30;
    let saldo: i64 = 1000;
    let semana = [4_u32, 7, 0, 9];
    let corto = String::from("sí");
    let largo = "página ".repeat(1000);

    println!("edad   {:>2} bytes", size_of_val(&edad));
    println!("saldo  {:>2} bytes", size_of_val(&saldo));
    println!("semana {:>2} bytes", size_of_val(&semana));
    println!("corto  {:>2} bytes", size_of_val(&corto));
    println!("largo  {:>2} bytes", size_of_val(&largo));
    println!("Sus textos: {} y {} bytes", corto.len(), largo.len());
}
