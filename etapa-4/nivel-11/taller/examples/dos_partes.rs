use std::slice;

fn partir(v: &mut [i32], en: usize) -> (&mut [i32], &mut [i32]) {
    let largo = v.len();
    assert!(en <= largo, "{en} está fuera de una lista de {largo}");
    let inicio = v.as_mut_ptr();
    // SAFETY: `en <= largo`, así que los dos tramos están dentro de `v` y no
    // se solapan. Las dos referencias viven tanto como el préstamo de `v`,
    // que nadie más puede usar mientras tanto.
    unsafe {
        (
            slice::from_raw_parts_mut(inicio, en),
            slice::from_raw_parts_mut(inicio.add(en), largo - en),
        )
    }
}

fn main() {
    let mut v = [1, 2, 3, 4, 5];
    let (a, b) = partir(&mut v, 2);
    a[0] = 10;
    b[0] = 30;
    println!("{v:?}");
}
