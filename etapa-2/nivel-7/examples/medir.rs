use std::collections::HashSet;

/// Compara cada valor con todos los que van detrás.
fn por_parejas(v: &[u32]) -> (bool, u64) {
    let mut pasos = 0;
    for i in 0..v.len() {
        for j in i + 1..v.len() {
            pasos += 1;
            if v[i] == v[j] {
                return (true, pasos);
            }
        }
    }
    (false, pasos)
}

/// Recuerda los que ya ha visto.
fn con_memoria(v: &[u32]) -> (bool, u64) {
    let mut vistos = HashSet::new();
    let mut pasos = 0;
    for &n in v {
        pasos += 1;
        if !vistos.insert(n) {
            return (true, pasos);
        }
    }
    (false, pasos)
}

fn main() {
    println!("{:>7} {:>13} {:>8}", "datos", "por parejas", "memoria");
    for n in [10, 100, 1000, 10_000] {
        let v: Vec<u32> = (0..n).collect();
        println!("{n:>7} {:>13} {:>8}", por_parejas(&v).1, con_memoria(&v).1);
    }
}
