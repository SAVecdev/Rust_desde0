//! Tablas ordenadas que se escriben una vez y no cambian nunca (SSTable).
//!
//! ```text
//! | bloque | bloque | … | pie: índice y filtro | dónde empieza el pie 8 | largo 4 |
//! ```

use crate::disco::Disco;
use crate::suma::crc32;
use std::cmp::Reverse;
use std::io;

/// Un valor de una clave en un momento. `None` es una lápida: «aquí se borró».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registro {
    pub clave: Vec<u8>,
    pub version: u64,
    pub valor: Option<Vec<u8>>,
}

impl Registro {
    /// Orden de la tabla: por clave y, dentro de cada una, primero lo reciente.
    pub fn orden(&self) -> (&[u8], Reverse<u64>) {
        (&self.clave, Reverse(self.version))
    }

    pub(crate) fn escribir(&self, salida: &mut Vec<u8>) {
        poner_bytes(salida, &self.clave);
        salida.extend(self.version.to_le_bytes());
        match &self.valor {
            None => salida.push(0),
            Some(v) => {
                salida.push(1);
                poner_bytes(salida, v);
            }
        }
    }

    pub(crate) fn leer(l: &mut Lector) -> io::Result<Self> {
        let clave = l.bytes()?;
        let version = l.u64()?;
        let valor = if l.u8()? == 1 { Some(l.bytes()?) } else { None };
        Ok(Self {
            clave,
            version,
            valor,
        })
    }
}

fn poner_bytes(salida: &mut Vec<u8>, bytes: &[u8]) {
    salida.extend((bytes.len() as u32).to_le_bytes());
    salida.extend(bytes);
}

/// Lee números y textos de unos bytes sin fiarse de los largos que anuncian.
pub(crate) struct Lector<'a>(pub &'a [u8]);

impl Lector<'_> {
    fn trozo(&mut self, n: usize) -> io::Result<&[u8]> {
        let (a, b) = self
            .0
            .split_at_checked(n)
            .ok_or(io::ErrorKind::UnexpectedEof)?;
        self.0 = b;
        Ok(a)
    }

    fn u8(&mut self) -> io::Result<u8> {
        Ok(self.trozo(1)?[0])
    }

    pub(crate) fn u32(&mut self) -> io::Result<u32> {
        let b = self.trozo(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub(crate) fn u64(&mut self) -> io::Result<u64> {
        Ok(u64::from(self.u32()?) | u64::from(self.u32()?) << 32)
    }

    fn bytes(&mut self) -> io::Result<Vec<u8>> {
        let n = self.u32()? as usize;
        Ok(self.trozo(n)?.to_vec())
    }
}

const BLOQUE: usize = 4096;
const BITS_POR_CLAVE: usize = 10;
const PREGUNTAS: u32 = 7;

/// Filtro de Bloom: responde «seguro que no está» o «puede que sí».
#[derive(Debug, Clone, Default)]
pub struct Filtro(Vec<u8>);

impl Filtro {
    pub fn para(claves: usize) -> Self {
        Self(vec![0; (claves * BITS_POR_CLAVE).div_ceil(8).max(8)])
    }

    fn bits(&self, clave: &[u8]) -> impl Iterator<Item = usize> + use<> {
        // FNV-1a de 64 bits. No es secreto ni falta que hace.
        let h = clave.iter().fold(0xCBF2_9CE4_8422_2325_u64, |h, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01B3)
        });
        let (a, b) = (h, h.rotate_left(32) | 1);
        let total = self.0.len() as u64 * 8;
        (0..PREGUNTAS).map(move |i| (a.wrapping_add(b.wrapping_mul(u64::from(i))) % total) as usize)
    }

    pub fn meter(&mut self, clave: &[u8]) {
        for bit in self.bits(clave) {
            self.0[bit / 8] |= 1 << (bit % 8);
        }
    }

    pub fn puede_estar(&self, clave: &[u8]) -> bool {
        self.bits(clave)
            .all(|bit| self.0[bit / 8] & 1 << (bit % 8) != 0)
    }
}

struct Entrada {
    primera: (Vec<u8>, Reverse<u64>),
    desde: u64,
    largo: usize,
}

/// Una tabla abierta: el índice y el filtro en memoria, los datos en el disco.
pub struct Tabla {
    pub nombre: String,
    indice: Vec<Entrada>,
    filtro: Filtro,
}

/// Convierte unos registros ya ordenados en los bytes de una tabla.
pub fn construir(registros: &[Registro]) -> Vec<u8> {
    debug_assert!(registros.is_sorted_by_key(|r| (r.clave.clone(), Reverse(r.version))));
    let (mut salida, mut indice, mut bloque) = (Vec::new(), Vec::new(), Vec::new());
    let mut filtro = Filtro::para(registros.len());
    let mut cuantos = 0_u32;
    let mut primera = 0;
    for (i, r) in registros.iter().enumerate() {
        filtro.meter(&r.clave);
        r.escribir(&mut bloque);
        if bloque.len() >= BLOQUE || i + 1 == registros.len() {
            poner_bytes(&mut indice, &registros[primera].clave);
            indice.extend(registros[primera].version.to_le_bytes());
            indice.extend((salida.len() as u64).to_le_bytes());
            indice.extend((bloque.len() as u32 + 4).to_le_bytes());
            salida.extend(crc32(&bloque).to_le_bytes());
            salida.append(&mut bloque);
            cuantos += 1;
            primera = i + 1;
        }
    }
    let mut pie = cuantos.to_le_bytes().to_vec();
    pie.append(&mut indice);
    poner_bytes(&mut pie, &filtro.0);
    let desde = salida.len() as u64;
    salida.extend(crc32(&pie).to_le_bytes());
    salida.append(&mut pie);
    let largo = salida.len() as u64 - desde;
    salida.extend(desde.to_le_bytes());
    salida.extend((largo as u32).to_le_bytes());
    salida
}

fn comprobar(bytes: &[u8]) -> io::Result<&[u8]> {
    let mal = || {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "bloque dañado: la suma no coincide",
        )
    };
    let (suma, datos) = bytes.split_first_chunk::<4>().ok_or_else(mal)?;
    if u32::from_le_bytes(*suma) == crc32(datos) {
        Ok(datos)
    } else {
        Err(mal())
    }
}

impl Tabla {
    pub fn abrir(disco: &impl Disco, nombre: &str) -> io::Result<Self> {
        let bytes = disco.leer(nombre)?;
        let corta = || io::Error::new(io::ErrorKind::InvalidData, "tabla incompleta");
        let cola = bytes.len().checked_sub(12).ok_or_else(corta)?;
        let mut l = Lector(&bytes[cola..]);
        let (desde, largo) = (l.u64()? as usize, l.u32()? as usize);
        let fin = desde.checked_add(largo).ok_or_else(corta)?;
        let mut pie = Lector(comprobar(bytes.get(desde..fin).ok_or_else(corta)?)?);
        let cuantos = pie.u32()?;
        let mut indice = Vec::new();
        for _ in 0..cuantos {
            let primera = (pie.bytes()?, Reverse(pie.u64()?));
            indice.push(Entrada {
                primera,
                desde: pie.u64()?,
                largo: pie.u32()? as usize,
            });
        }
        Ok(Self {
            nombre: nombre.to_string(),
            indice,
            filtro: Filtro(pie.bytes()?),
        })
    }

    fn bloque(&self, disco: &impl Disco, i: usize) -> io::Result<Vec<Registro>> {
        let Some(e) = self.indice.get(i) else {
            return Ok(Vec::new());
        };
        let bytes = disco.leer_trozo(&self.nombre, e.desde, e.largo)?;
        let mut l = Lector(comprobar(&bytes)?);
        let mut registros = Vec::new();
        while !l.0.is_empty() {
            registros.push(Registro::leer(&mut l)?);
        }
        Ok(registros)
    }

    /// El valor más reciente de `clave` que no sea posterior a `version`.
    pub fn buscar(
        &self,
        disco: &impl Disco,
        clave: &[u8],
        version: u64,
    ) -> io::Result<Option<Registro>> {
        if !self.filtro.puede_estar(clave) {
            return Ok(None);
        }
        let buscado = (clave, Reverse(version));
        let i = self
            .indice
            .partition_point(|e| (&e.primera.0[..], e.primera.1) <= buscado)
            .saturating_sub(1);
        // Puede ser el último de un bloque o el primero del siguiente.
        for j in [i, i + 1] {
            if let Some(r) = self
                .bloque(disco, j)?
                .into_iter()
                .find(|r| r.orden() >= buscado)
            {
                return Ok((r.clave == clave).then_some(r));
            }
        }
        Ok(None)
    }

    pub fn todos(&self, disco: &impl Disco) -> io::Result<Vec<Registro>> {
        let mut salida = Vec::new();
        for i in 0..self.indice.len() {
            salida.append(&mut self.bloque(disco, i)?);
        }
        Ok(salida)
    }

    pub fn bloques(&self) -> usize {
        self.indice.len()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::disco::DiscoDePrueba;

    fn ejemplo() -> Vec<Registro> {
        (0..900_u64)
            .flat_map(|n| {
                (0..3).map(move |v| Registro {
                    clave: format!("clave {n:04}").into_bytes(),
                    version: 30 - v * 10,
                    valor: (v != 1).then(|| format!("valor {n} v{v}").into_bytes()),
                })
            })
            .collect()
    }

    #[test]
    fn encuentra_la_version_correcta() -> io::Result<()> {
        let mut d = DiscoDePrueba::nuevo();
        let registros = ejemplo();
        d.anadir("t", &construir(&registros))?;
        let t = Tabla::abrir(&d, "t")?;
        assert!(t.bloques() > 10);
        for n in (0..900).step_by(7) {
            let clave = format!("clave {n:04}").into_bytes();
            for (foto, version) in [
                (99, Some(30)),
                (30, Some(30)),
                (29, Some(20)),
                (10, Some(10)),
                (9, None),
            ] {
                let r = t.buscar(&d, &clave, foto)?;
                assert_eq!(r.map(|r| r.version), version, "{n} a {foto}");
            }
        }
        assert_eq!(t.buscar(&d, b"clave 0001x", 99)?, None);
        assert_eq!(t.todos(&d)?, registros);
        Ok(())
    }

    #[test]
    fn un_bloque_danado_se_nota() -> io::Result<()> {
        let mut d = DiscoDePrueba::nuevo();
        d.anadir("t", &construir(&ejemplo()))?;
        d.estropear("t", 100);
        let t = Tabla::abrir(&d, "t")?;
        assert!(t.buscar(&d, b"clave 0000", 99).is_err());
        assert!(t.buscar(&d, b"clave 0800", 99)?.is_some());
        Ok(())
    }
}
