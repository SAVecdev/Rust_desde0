/// Primera posición cuyo valor es mayor o igual que `x`.
fn primera_no_menor(v: &[i32], x: i32) -> usize {
    let (mut desde, mut hasta) = (0, v.len());
    // Invariante: todo lo anterior a `desde` es menor que x
    //             y todo desde `hasta` en adelante no lo es.
    while desde < hasta {
        let medio = desde + (hasta - desde) / 2;
        if v[medio] < x {
            desde = medio + 1;
        } else {
            hasta = medio;
        }
    }
    desde
}

fn buscar(v: &[i32], x: i32) -> Option<usize> {
    let i = primera_no_menor(v, x);
    (v.get(i) == Some(&x)).then_some(i)
}

fn main() {
    let v = [2, 5, 5, 5, 9, 14];
    for x in [5, 6, 1, 99] {
        println!(
            "{x:>2}: {:?}, iría en {}",
            buscar(&v, x),
            primera_no_menor(&v, x)
        );
    }
}
