#[derive(Default)]
pub struct Monticulo(Vec<u32>);

impl Monticulo {
    pub fn meter(&mut self, x: u32) {
        self.0.push(x);
        let mut i = self.0.len() - 1;
        while i > 0 && self.0[(i - 1) / 2] < self.0[i] {
            self.0.swap(i, (i - 1) / 2);
            i = (i - 1) / 2;
        }
    }

    pub fn sacar(&mut self) -> Option<u32> {
        if self.0.is_empty() {
            return None;
        }
        let mayor = self.0.swap_remove(0);
        let mut i = 0;
        loop {
            let hijos = [2 * i + 1, 2 * i + 2];
            let Some(h) = hijos
                .into_iter()
                .filter(|&h| h < self.0.len())
                .max_by_key(|&h| self.0[h])
            else {
                break;
            };
            if self.0[h] <= self.0[i] {
                break;
            }
            self.0.swap(i, h);
            i = h;
        }
        Some(mayor)
    }
}

fn main() {
    let mut m = Monticulo::default();
    for x in [3, 9, 4, 1, 7] {
        m.meter(x);
        println!("meto {x}: {:?}", m.0);
    }
    while let Some(x) = m.sacar() {
        print!("{x} ");
    }
    println!();
}
