use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

pub struct Cache<K, V> {
    capacidad: usize,
    turno: u64,
    datos: HashMap<K, (V, u64)>,
    por_turno: BTreeMap<u64, K>,
}

impl<K: Hash + Eq + Clone, V> Cache<K, V> {
    pub fn nueva(capacidad: usize) -> Self {
        Self {
            capacidad,
            turno: 0,
            datos: HashMap::new(),
            por_turno: BTreeMap::new(),
        }
    }

    pub fn ver(&mut self, clave: &K) -> Option<&V> {
        let (valor, turno) = self.datos.get_mut(clave)?;
        self.por_turno.remove(turno);
        self.turno += 1;
        *turno = self.turno;
        self.por_turno.insert(self.turno, clave.clone());
        Some(valor)
    }

    pub fn poner(&mut self, clave: K, valor: V) {
        if self.capacidad == 0 {
            return;
        }
        if let Some((_, turno)) = self.datos.remove(&clave) {
            self.por_turno.remove(&turno);
        } else if self.datos.len() == self.capacidad
            && let Some((_, antigua)) = self.por_turno.pop_first()
        {
            self.datos.remove(&antigua);
        }
        self.turno += 1;
        self.por_turno.insert(self.turno, clave.clone());
        self.datos.insert(clave, (valor, self.turno));
    }
}

fn main() {
    let mut c = Cache::nueva(2);
    c.poner("a", 1);
    c.poner("b", 2);
    println!("{:?}", c.ver(&"a"));
    c.poner("c", 3);
    println!("{:?}", c.ver(&"b"));
    println!("{:?}", c.ver(&"c"));
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use proptest::prelude::*;

    /// Una lista, con la más reciente al final.
    struct Tonta(usize, Vec<(u8, u8)>);

    impl Tonta {
        fn ver(&mut self, clave: u8) -> Option<u8> {
            let i = self.1.iter().position(|(k, _)| *k == clave)?;
            let par = self.1.remove(i);
            self.1.push(par);
            Some(par.1)
        }

        fn poner(&mut self, clave: u8, valor: u8) {
            self.1.retain(|(k, _)| *k != clave);
            self.1.push((clave, valor));
            if self.1.len() > self.0 {
                self.1.remove(0);
            }
        }
    }

    proptest! {
        #[test]
        fn hace_lo_mismo_que_la_tonta(
            capacidad in 0_usize..4,
            ordenes in prop::collection::vec((any::<bool>(), 0_u8..6, any::<u8>()), 0..60),
        ) {
            let mut cache = Cache::nueva(capacidad);
            let mut tonta = Tonta(capacidad, Vec::new());
            for (ver, clave, valor) in ordenes {
                if ver {
                    prop_assert_eq!(cache.ver(&clave).copied(), tonta.ver(clave));
                } else {
                    cache.poner(clave, valor);
                    tonta.poner(clave, valor);
                }
                prop_assert_eq!(cache.datos.len(), cache.por_turno.len());
            }
        }
    }
}
