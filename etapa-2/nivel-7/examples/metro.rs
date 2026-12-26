use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

const NOMBRES: [&str; 7] = [
    "Puerto",
    "Mercado",
    "Museo",
    "Estación",
    "Parque",
    "Universidad",
    "Faro",
];

/// Para cada estación, sus vecinas y los minutos.
type Red = Vec<Vec<(usize, u32)>>;

fn red() -> Red {
    let mut r = vec![Vec::new(); NOMBRES.len()];
    for (a, b, min) in [
        (0, 1, 4),
        (1, 2, 3),
        (2, 3, 2),
        (1, 3, 9),
        (3, 5, 6),
        (2, 4, 4),
        (4, 5, 1),
    ] {
        r[a].push((b, min));
        r[b].push((a, min));
    }
    r
}

/// Paradas desde el origen hasta cada estación.
fn anchura(r: &Red, origen: usize) -> Vec<Option<u32>> {
    let mut paradas = vec![None; r.len()];
    paradas[origen] = Some(0);
    let mut cola = VecDeque::from([(origen, 0)]);
    while let Some((aqui, distancia)) = cola.pop_front() {
        for &(vecina, _) in &r[aqui] {
            if paradas[vecina].is_none() {
                paradas[vecina] = Some(distancia + 1);
                cola.push_back((vecina, distancia + 1));
            }
        }
    }
    paradas
}

/// Minutos desde el origen hasta cada estación.
fn dijkstra(r: &Red, origen: usize) -> Vec<Option<u32>> {
    let mut mejor = vec![None; r.len()];
    mejor[origen] = Some(0);
    let mut pendientes = BinaryHeap::from([Reverse((0, origen))]);
    while let Some(Reverse((minutos, aqui))) = pendientes.pop() {
        if mejor[aqui].is_some_and(|m| minutos > m) {
            continue; // apunte viejo
        }
        for &(vecina, tramo) in &r[aqui] {
            let nuevo = minutos + tramo;
            if mejor[vecina].is_none_or(|m| nuevo < m) {
                mejor[vecina] = Some(nuevo);
                pendientes.push(Reverse((nuevo, vecina)));
            }
        }
    }
    mejor
}

fn main() {
    let r = red();
    let (paradas, minutos) = (anchura(&r, 0), dijkstra(&r, 0));
    for (i, nombre) in NOMBRES.iter().enumerate() {
        println!(
            "{nombre:<12} {:?} paradas, {:?} min",
            paradas[i], minutos[i]
        );
    }
}
