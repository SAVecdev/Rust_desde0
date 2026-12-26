use std::hash::{BuildHasher, Hash, RandomState};

pub struct Mapa<K, V> {
    cajones: Vec<Vec<(K, V)>>,
    largo: usize,
    azar: RandomState,
}

impl<K: Hash + Eq, V> Mapa<K, V> {
    pub fn nuevo() -> Self {
        Self {
            cajones: (0..4).map(|_| Vec::new()).collect(),
            largo: 0,
            azar: RandomState::new(),
        }
    }

    fn cajon(&self, clave: &K) -> usize {
        (self.azar.hash_one(clave) % self.cajones.len() as u64) as usize
    }

    pub fn insertar(&mut self, clave: K, valor: V) -> Option<V> {
        let i = self.cajon(&clave);
        if let Some((_, viejo)) = self.cajones[i].iter_mut().find(|(k, _)| *k == clave) {
            return Some(std::mem::replace(viejo, valor));
        }
        self.cajones[i].push((clave, valor));
        self.largo += 1;
        if self.largo > self.cajones.len() {
            self.crecer();
        }
        None
    }

    pub fn ver(&self, clave: &K) -> Option<&V> {
        self.cajones[self.cajon(clave)]
            .iter()
            .find(|(k, _)| k == clave)
            .map(|(_, v)| v)
    }

    pub fn quitar(&mut self, clave: &K) -> Option<V> {
        let i = self.cajon(clave);
        let j = self.cajones[i].iter().position(|(k, _)| k == clave)?;
        self.largo -= 1;
        Some(self.cajones[i].swap_remove(j).1)
    }

    fn crecer(&mut self) {
        let nuevos = self.cajones.len() * 2;
        let viejos =
            std::mem::replace(&mut self.cajones, (0..nuevos).map(|_| Vec::new()).collect());
        for (clave, valor) in viejos.into_iter().flatten() {
            let i = self.cajon(&clave);
            self.cajones[i].push((clave, valor));
        }
    }
}

fn main() {
    let mut m = Mapa::nuevo();
    for n in 0..1000 {
        m.insertar(format!("clave {n}"), n);
    }
    println!("{:?} {:?}", m.ver(&"clave 7".into()), m.ver(&"nada".into()));
    println!("{:?}", m.insertar("clave 7".into(), 700));
    println!(
        "{:?} {:?}",
        m.quitar(&"clave 7".into()),
        m.ver(&"clave 7".into())
    );
    println!("{} claves en {} cajones", m.largo, m.cajones.len());
}
