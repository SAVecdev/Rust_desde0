//! Árbol B+ de `u64` a `u64` guardado en páginas.

use crate::cache::Cache;
use crate::pagina::Pagina;
use std::io::{self, Read, Seek, Write};

/// Claves por nodo. Con 16 bytes por pareja caben 254 en una página.
pub const MAXIMO: usize = 254;
const NINGUNA: u32 = u32::MAX;

#[derive(Debug, Clone, Default)]
struct Nodo {
    hoja: bool,
    /// Hoja que sigue por la derecha.
    siguiente: u32,
    /// En una hoja, clave y valor. En un nodo interno, clave mínima e hijo.
    parejas: Vec<(u64, u64)>,
}

impl Nodo {
    fn leer(p: &Pagina) -> Self {
        let c = p.cuerpo();
        let cuantas = usize::from(u16::from_le_bytes([c[2], c[3]]));
        let numero = |b: &[u8]| b.iter().rev().fold(0, |n, &x| n << 8 | u64::from(x));
        Self {
            hoja: c[0] == 1,
            siguiente: numero(&c[4..8]) as u32,
            parejas: c[8..8 + cuantas * 16]
                .as_chunks::<16>()
                .0
                .iter()
                .map(|p| (numero(&p[..8]), numero(&p[8..])))
                .collect(),
        }
    }

    fn escribir(&self, p: &mut Pagina) {
        let c = p.cuerpo_mut();
        c[0] = u8::from(self.hoja);
        c[2..4].copy_from_slice(&(self.parejas.len() as u16).to_le_bytes());
        c[4..8].copy_from_slice(&self.siguiente.to_le_bytes());
        for (hueco, (clave, valor)) in c[8..].as_chunks_mut::<16>().0.iter_mut().zip(&self.parejas)
        {
            hueco[..8].copy_from_slice(&clave.to_le_bytes());
            hueco[8..].copy_from_slice(&valor.to_le_bytes());
        }
    }

    /// Por qué hijo hay que bajar para encontrar `clave`.
    fn hijo(&self, clave: u64) -> usize {
        self.parejas
            .partition_point(|(k, _)| *k <= clave)
            .saturating_sub(1)
    }
}

pub struct Arbol<A> {
    cache: Cache<A>,
    maximo: usize,
}

impl<A: Read + Write + Seek> Arbol<A> {
    /// Abre un árbol, o crea uno vacío si el archivo no tiene páginas.
    pub fn abrir(cache: Cache<A>) -> io::Result<Self> {
        Self::con_maximo(cache, MAXIMO)
    }

    /// Con nodos más pequeños se ven mejor las divisiones.
    pub fn con_maximo(mut cache: Cache<A>, maximo: usize) -> io::Result<Self> {
        assert!(
            (3..=MAXIMO).contains(&maximo),
            "entre 3 y {MAXIMO} claves por nodo"
        );
        if cache.paginas() == 0 {
            cache.nueva()?; // página 0: dónde está la raíz
            let raiz = cache.nueva()?;
            Nodo {
                hoja: true,
                siguiente: NINGUNA,
                parejas: vec![],
            }
            .escribir(cache.cambiar(raiz)?);
            cache.cambiar(0)?.cuerpo_mut()[..4].copy_from_slice(&raiz.to_le_bytes());
        }
        Ok(Self { cache, maximo })
    }

    pub fn cache(&mut self) -> &mut Cache<A> {
        &mut self.cache
    }

    fn raiz(&mut self) -> io::Result<u32> {
        let c = self.cache.ver(0)?.cuerpo();
        Ok(u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
    }

    fn nodo(&mut self, pagina: u32) -> io::Result<Nodo> {
        Ok(Nodo::leer(self.cache.ver(pagina)?))
    }

    /// Baja desde la raíz hasta la hoja donde está o estaría la clave.
    fn hoja_de(&mut self, clave: u64) -> io::Result<Nodo> {
        let mut nodo = self.raiz().and_then(|r| self.nodo(r))?;
        while !nodo.hoja {
            nodo = self.nodo(nodo.parejas[nodo.hijo(clave)].1 as u32)?;
        }
        Ok(nodo)
    }

    pub fn buscar(&mut self, clave: u64) -> io::Result<Option<u64>> {
        let hoja = self.hoja_de(clave)?;
        Ok(hoja
            .parejas
            .binary_search_by_key(&clave, |p| p.0)
            .ok()
            .map(|i| hoja.parejas[i].1))
    }

    /// Las parejas con clave entre `desde` y `hasta`, incluidas las dos.
    pub fn rango(&mut self, desde: u64, hasta: u64) -> io::Result<Vec<(u64, u64)>> {
        let mut hoja = self.hoja_de(desde)?;
        let mut salida = Vec::new();
        loop {
            salida.extend(
                hoja.parejas
                    .iter()
                    .filter(|p| (desde..=hasta).contains(&p.0)),
            );
            let acabado = hoja.parejas.last().is_some_and(|p| p.0 > hasta);
            if acabado || hoja.siguiente == NINGUNA {
                return Ok(salida);
            }
            hoja = self.nodo(hoja.siguiente)?;
        }
    }

    /// Guarda una pareja y devuelve el valor que había antes.
    pub fn insertar(&mut self, clave: u64, valor: u64) -> io::Result<Option<u64>> {
        let raiz = self.raiz()?;
        let (viejo, hermana) = self.insertar_en(raiz, clave, valor)?;
        if let Some(derecha) = hermana {
            // La raíz se ha partido: el árbol crece por arriba.
            let nueva = self.cache.nueva()?;
            let parejas = vec![(0, u64::from(raiz)), derecha];
            Nodo {
                hoja: false,
                siguiente: NINGUNA,
                parejas,
            }
            .escribir(self.cache.cambiar(nueva)?);
            self.cache.cambiar(0)?.cuerpo_mut()[..4].copy_from_slice(&nueva.to_le_bytes());
        }
        Ok(viejo)
    }

    /// Devuelve el valor anterior y, si el nodo se partió, su nueva hermana.
    #[allow(clippy::type_complexity)]
    fn insertar_en(
        &mut self,
        pagina: u32,
        clave: u64,
        valor: u64,
    ) -> io::Result<(Option<u64>, Option<(u64, u64)>)> {
        let mut nodo = self.nodo(pagina)?;
        let mut viejo = None;
        if nodo.hoja {
            match nodo.parejas.binary_search_by_key(&clave, |p| p.0) {
                Ok(i) => viejo = Some(std::mem::replace(&mut nodo.parejas[i].1, valor)),
                Err(i) => nodo.parejas.insert(i, (clave, valor)),
            }
        } else {
            let i = nodo.hijo(clave);
            let (v, hermana) = self.insertar_en(nodo.parejas[i].1 as u32, clave, valor)?;
            let Some(hermana) = hermana else {
                return Ok((v, None));
            };
            viejo = v;
            nodo.parejas.insert(i + 1, hermana);
        }
        let mut hermana = None;
        if nodo.parejas.len() > self.maximo {
            let derecha = nodo.parejas.split_off(nodo.parejas.len() / 2);
            let numero = self.cache.nueva()?;
            hermana = Some((derecha[0].0, u64::from(numero)));
            Nodo {
                hoja: nodo.hoja,
                siguiente: nodo.siguiente,
                parejas: derecha,
            }
            .escribir(self.cache.cambiar(numero)?);
            if nodo.hoja {
                nodo.siguiente = numero;
            }
        }
        nodo.escribir(self.cache.cambiar(pagina)?);
        Ok((viejo, hermana))
    }

    /// Una línea por piso, para verlo.
    pub fn dibujo(&mut self) -> io::Result<String> {
        let mut texto = String::new();
        let mut piso = vec![self.raiz()?];
        while !piso.is_empty() {
            let mut abajo = Vec::new();
            for &p in &piso {
                let nodo = self.nodo(p)?;
                let claves: Vec<String> = nodo.parejas.iter().map(|p| p.0.to_string()).collect();
                texto += &format!("[{}] ", claves.join(" "));
                if !nodo.hoja {
                    abajo.extend(nodo.parejas.iter().map(|p| p.1 as u32));
                }
            }
            texto = texto.trim_end().to_string() + "\n";
            piso = abajo;
        }
        Ok(texto)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::collections::BTreeMap;
    use std::io::Cursor;

    #[test]
    fn igual_que_btreemap() -> io::Result<()> {
        for maximo in [3, 4, 7, MAXIMO] {
            let cache = Cache::abrir(Cursor::new(Vec::new()), 8)?;
            let mut mio = Arbol::con_maximo(cache, maximo)?;
            let mut bueno = BTreeMap::new();
            let mut n = 7_u64;
            for i in 0..3000 {
                n = n.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                let clave = (n >> 33) % 2000;
                assert_eq!(mio.insertar(clave, i)?, bueno.insert(clave, i));
            }
            for clave in 0..2000 {
                assert_eq!(mio.buscar(clave)?, bueno.get(&clave).copied());
            }
            let esperado: Vec<_> = bueno.range(300..=900).map(|(a, b)| (*a, *b)).collect();
            assert_eq!(mio.rango(300, 900)?, esperado);
        }
        Ok(())
    }
}
