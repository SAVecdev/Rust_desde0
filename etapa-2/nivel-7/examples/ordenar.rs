/// Coloca cada elemento en su sitio entre los anteriores, como las cartas.
fn insercion(v: &mut [u32], pasos: &mut u64) {
    for i in 1..v.len() {
        let mut j = i;
        while j > 0 {
            *pasos += 1;
            if v[j - 1] <= v[j] {
                break;
            }
            v.swap(j - 1, j);
            j -= 1;
        }
    }
}

/// Ordena cada mitad y junta las dos.
fn mezcla(v: &[u32], pasos: &mut u64) -> Vec<u32> {
    if v.len() < 2 {
        return v.to_vec();
    }
    let (a, b) = v.split_at(v.len() / 2);
    let (a, b) = (mezcla(a, pasos), mezcla(b, pasos));
    let (mut a, mut b) = (a.into_iter().peekable(), b.into_iter().peekable());
    let mut salida = Vec::with_capacity(v.len());
    while let (Some(x), Some(y)) = (a.peek(), b.peek()) {
        *pasos += 1;
        salida.extend(if x <= y { a.next() } else { b.next() });
    }
    salida.extend(a);
    salida.extend(b);
    salida
}

/// Elige un pivote, deja los menores delante y repite en cada lado.
fn rapida(v: &mut [u32], pasos: &mut u64) {
    if v.len() < 2 {
        return;
    }
    let ultimo = v.len() - 1;
    let mut frontera = 0;
    for i in 0..ultimo {
        *pasos += 1;
        if v[i] < v[ultimo] {
            v.swap(i, frontera);
            frontera += 1;
        }
    }
    v.swap(frontera, ultimo);
    let (menores, resto) = v.split_at_mut(frontera);
    rapida(menores, pasos);
    rapida(&mut resto[1..], pasos);
}

fn main() {
    let ordenados: Vec<u32> = (0..1000).collect();
    let revueltos: Vec<u32> = (0..1000).map(|i| i * 7919 % 1009).collect();
    println!(
        "{:<10} {:>9} {:>7} {:>7}",
        "1000 datos", "inserción", "mezcla", "rápida"
    );
    for (nombre, datos) in [("revueltos", &revueltos), ("ordenados", &ordenados)] {
        let mut p = [0; 3];
        let mut a = datos.clone();
        insercion(&mut a, &mut p[0]);
        let b = mezcla(datos, &mut p[1]);
        let mut c = datos.clone();
        rapida(&mut c, &mut p[2]);
        assert!(a.is_sorted() && a == b && b == c);
        println!("{nombre:<10} {:>9} {:>7} {:>7}", p[0], p[1], p[2]);
    }
}
