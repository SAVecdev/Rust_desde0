use std::thread;

fn main() {
    let notas = vec![7, 9, 5, 10, 4, 6];
    let (primera, segunda) = notas.split_at(notas.len() / 2);

    let (a, b) = thread::scope(|s| {
        let a = s.spawn(|| primera.iter().sum::<i32>());
        let b = s.spawn(|| segunda.iter().sum::<i32>());
        (a.join().unwrap(), b.join().unwrap())
    });

    println!("{a} + {b} = {}", a + b);
    println!("La lista sigue aquí: {notas:?}");
}
