//! Un programa lento con un culpable escondido. Búscalo con un perfilador.

use std::time::Instant;

/// Las palabras distintas, en el orden en que aparecen.
#[inline(never)]
fn distintas(texto: &str) -> Vec<&str> {
    let mut vistas = Vec::new();
    for palabra in texto.split_whitespace() {
        if !vistas.contains(&palabra) {
            vistas.push(palabra);
        }
    }
    vistas
}

/// Parece el sospechoso: ordena, y ordenar suena a caro.
#[inline(never)]
fn mas_largas(mut palabras: Vec<&str>) -> Vec<&str> {
    palabras.sort_by_key(|p| std::cmp::Reverse(p.len()));
    palabras.truncate(3);
    palabras
}

#[inline(never)]
fn preparar(cuantas: u32) -> String {
    (0..cuantas)
        .map(|i| format!("{:x} ", i.wrapping_mul(2_654_435_761) % 12_000))
        .collect()
}

fn main() {
    let reloj = Instant::now();
    let texto = preparar(60_000);
    let preparado = reloj.elapsed();
    let palabras = distintas(&texto);
    let cuantas = palabras.len();
    let separado = reloj.elapsed();
    let largas = mas_largas(palabras);
    let total = reloj.elapsed();
    println!(
        "{cuantas} distintas, {} letras la más larga",
        largas[0].len()
    );
    eprintln!("preparar  {preparado:?}");
    eprintln!("distintas {:?}", separado - preparado);
    eprintln!("ordenar   {:?}", total - separado);
}
