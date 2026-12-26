use std::ops::Mul;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Matriz<const F: usize, const C: usize>([[i64; C]; F]);

impl<const F: usize, const C: usize, const D: usize> Mul<Matriz<C, D>> for Matriz<F, C> {
    type Output = Matriz<F, D>;

    fn mul(self, otra: Matriz<C, D>) -> Matriz<F, D> {
        let mut salida = [[0; D]; F];
        for (f, fila) in salida.iter_mut().enumerate() {
            for (d, celda) in fila.iter_mut().enumerate() {
                *celda = (0..C).map(|c| self.0[f][c] * otra.0[c][d]).sum();
            }
        }
        Matriz(salida)
    }
}

fn main() {
    let a = Matriz([[1, 2, 3], [4, 5, 6]]); // 2 × 3
    let b = Matriz([[1], [0], [2]]); // 3 × 1
    let c = a * b;
    println!("{c:?}");
    println!("{} bytes, sin pedir memoria", size_of_val(&c));
}
