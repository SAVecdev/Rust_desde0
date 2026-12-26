fn ordenar(cuantas: usize, antes: &[(usize, usize)]) -> Option<Vec<usize>> {
    let mut siguientes = vec![Vec::new(); cuantas];
    let mut faltan = vec![0; cuantas];
    for &(a, b) in antes {
        siguientes[a].push(b);
        faltan[b] += 1;
    }
    let mut listas: Vec<usize> = (0..cuantas).filter(|&t| faltan[t] == 0).collect();
    let mut orden = Vec::new();
    while let Some(t) = listas.pop() {
        orden.push(t);
        for &s in &siguientes[t] {
            faltan[s] -= 1;
            if faltan[s] == 0 {
                listas.push(s);
            }
        }
    }
    (orden.len() == cuantas).then_some(orden)
}

fn main() {
    let ropa = ["zapatos", "calcetines", "pantalón", "cinturón"];
    let orden = ordenar(4, &[(1, 0), (2, 0), (2, 3)]);
    println!(
        "{:?}",
        orden.map(|o| o.into_iter().map(|i| ropa[i]).collect::<Vec<_>>())
    );
    println!("{:?}", ordenar(2, &[(0, 1), (1, 0)]));
}
