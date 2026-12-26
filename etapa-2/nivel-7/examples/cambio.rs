/// Siempre la más grande que quepa. `monedas` va de mayor a menor.
fn voraz(monedas: &[usize], mut total: usize) -> Option<usize> {
    let mut cuantas = 0;
    for &m in monedas {
        cuantas += total / m;
        total %= m;
    }
    (total == 0).then_some(cuantas)
}

/// Prueba todas las posibilidades.
fn todas(monedas: &[usize], total: usize, llamadas: &mut u64) -> Option<usize> {
    *llamadas += 1;
    if total == 0 {
        return Some(0);
    }
    monedas
        .iter()
        .filter(|&&m| m <= total)
        .filter_map(|m| todas(monedas, total - m, llamadas))
        .min()
        .map(|n| n + 1)
}

/// Resuelve primero los pequeños y los apunta.
fn dinamica(monedas: &[usize], total: usize) -> Option<usize> {
    let mut mejor = vec![Some(0)];
    for t in 1..=total {
        let m = monedas
            .iter()
            .filter(|&&m| m <= t)
            .filter_map(|&m| mejor[t - m])
            .min();
        mejor.push(m.map(|n: usize| n + 1));
    }
    mejor[total]
}

fn main() {
    let raras = [4, 3, 1];
    for total in [6, 15, 25] {
        let mut llamadas = 0;
        let t = todas(&raras, total, &mut llamadas);
        println!(
            "{total:>3}: voraz {:?}, todas {t:?} ({llamadas} llamadas), dinámica {:?}",
            voraz(&raras, total),
            dinamica(&raras, total)
        );
    }
    println!("{:?}", dinamica(&raras, 10_000));
}
