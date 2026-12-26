fn factorial(n: u32) -> u64 {
    assert!(n <= 20);
    if n == 0 {
        return 1;
    }
    u64::from(n) * factorial(n - 1)
}

fn iterativo(n: u32) -> u64 {
    assert!(n <= 20);
    let mut producto = 1;
    for factor in 1..=n {
        producto *= u64::from(factor);
    }
    producto
}

fn main() {
    for n in [0, 1, 3, 4] {
        println!("{n}! = {} / {}", factorial(n), iterativo(n));
    }
}
