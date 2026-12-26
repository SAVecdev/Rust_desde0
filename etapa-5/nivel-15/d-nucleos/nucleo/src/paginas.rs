//! Páginas de memoria y espacios de direcciones (Sv39).
use crate::exclusiva::Exclusiva;
use alloc::vec::Vec;
use core::ops::BitOr;
use core::ptr::NonNull;

pub const PAGINA: usize = 4096;
const FIN_RAM: usize = 0x8800_0000;

type Bytes = [u8; PAGINA];

/// Páginas que nadie usa, una tras otra.
struct Libres {
    devueltas: Option<NonNull<Libre>>,
    /// Desde aquí hasta `FIN_RAM` no se ha tocado nada.
    sin_estrenar: usize,
    cuantas: usize,
}
struct Libre(Option<NonNull<Libre>>);
// SAFETY: las páginas libres no pertenecen a nadie.
unsafe impl Send for Libres {}

static LIBRES: Exclusiva<Libres> = Exclusiva::new(Libres {
    devueltas: None,
    sin_estrenar: 0,
    cuantas: 0,
});

/// Una página física con dueño. Al soltarla, vuelve a estar libre.
pub struct Hoja(NonNull<Bytes>);
// SAFETY: una `Hoja` es la única dueña de su página.
unsafe impl Send for Hoja {}

impl Hoja {
    /// Entrega una página **llena de ceros**, o `None` si no queda memoria.
    pub fn nueva() -> Option<Self> {
        let p = LIBRES.con(|l| {
            if l.sin_estrenar == 0 {
                l.sin_estrenar = simbolo(&raw const _inicio_libre);
                l.cuantas = (FIN_RAM - l.sin_estrenar) / PAGINA;
            }
            let p = if let Some(p) = l.devueltas {
                // SAFETY: está en la lista de libres, así que guarda un `Libre`.
                l.devueltas = unsafe { p.as_ref().0 };
                p.cast()
            } else if l.sin_estrenar < FIN_RAM {
                let p = NonNull::new(l.sin_estrenar as *mut Bytes)?;
                l.sin_estrenar += PAGINA;
                p
            } else {
                return None;
            };
            l.cuantas -= 1;
            Some(p)
        })?;
        // SAFETY: la página acaba de salir de la lista: es solo nuestra.
        unsafe { p.write_bytes(0, 1) };
        Some(Self(p))
    }

    pub fn direccion(&self) -> usize {
        self.0.addr().get()
    }

    pub fn bytes(&mut self) -> &mut Bytes {
        // SAFETY: somos los únicos dueños.
        unsafe { self.0.as_mut() }
    }
}

impl Drop for Hoja {
    fn drop(&mut self) {
        LIBRES.con(|l| {
            let p = self.0.cast::<Libre>();
            // SAFETY: nadie más conoce esta página, y cabe un `Libre`.
            unsafe { p.write(Libre(l.devueltas)) };
            l.devueltas = Some(p);
            l.cuantas += 1;
        });
    }
}

pub fn libres() -> usize {
    LIBRES.con(|l| l.cuantas)
}

unsafe extern "C" {
    static _arranque: u8;
    static _fin_codigo: u8;
    static _fin_constantes: u8;
    static _inicio_libre: u8;
}

fn simbolo(s: *const u8) -> usize {
    s.addr()
}

/// Lo que se puede hacer con una página.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Permisos(usize);

impl Permisos {
    const VALIDA: usize = 1;
    pub const LEER: Self = Self(1 << 1);
    pub const ESCRIBIR: Self = Self(1 << 2);
    pub const EJECUTAR: Self = Self(1 << 3);
    const DE_USUARIO: usize = 1 << 4;
    /// «Ya se ha leído» y «ya se ha escrito». Los ponemos de antemano.
    const TOCADA: usize = 1 << 6 | 1 << 7;

    pub fn incluye(self, otros: Self) -> bool {
        self.0 & otros.0 == otros.0
    }
}

impl BitOr for Permisos {
    type Output = Self;
    fn bitor(self, otro: Self) -> Self {
        Self(self.0 | otro.0)
    }
}

/// Lo que un programa cree que es la memoria.
pub struct Espacio {
    raiz: Hoja,
    /// Las tablas intermedias.
    tablas: Vec<Hoja>,
    /// Las páginas con datos del programa.
    datos: Vec<Hoja>,
}

/// En qué casilla de la tabla de ese nivel hay que mirar.
fn casilla(virtual_: usize, nivel: usize) -> usize {
    virtual_ >> (12 + 9 * nivel) & 0x1ff
}

impl Espacio {
    /// Un espacio que solo contiene el código del núcleo, en modo lectura.
    pub fn nuevo() -> Option<Self> {
        let mut e = Self {
            raiz: Hoja::nueva()?,
            tablas: Vec::new(),
            datos: Vec::new(),
        };
        let codigo = simbolo(&raw const _arranque)..simbolo(&raw const _fin_codigo);
        let constantes = codigo.end..simbolo(&raw const _fin_constantes);
        for d in codigo.step_by(PAGINA) {
            e.apuntar(d, d, Permisos::LEER | Permisos::EJECUTAR)?;
        }
        for d in constantes.step_by(PAGINA) {
            e.apuntar(d, d, Permisos::LEER)?;
        }
        Some(e)
    }

    /// Añade una página nueva y a cero en la dirección virtual que se pide.
    pub fn estrenar(&mut self, virtual_: usize, permisos: Permisos) -> Option<()> {
        let hoja = Hoja::nueva()?;
        self.apuntar(virtual_, hoja.direccion(), permisos)?;
        self.datos.push(hoja);
        Some(())
    }

    fn apuntar(&mut self, virtual_: usize, fisica: usize, permisos: Permisos) -> Option<()> {
        let mut tabla = self.raiz.direccion();
        for nivel in [2, 1] {
            let entrada = entrada_de(tabla, casilla(virtual_, nivel));
            // SAFETY: `tabla` es una página nuestra y la casilla es menor que 512.
            unsafe {
                if entrada.read() & Permisos::VALIDA == 0 {
                    let hoja = Hoja::nueva()?;
                    entrada.write(hoja.direccion() >> 12 << 10 | Permisos::VALIDA);
                    self.tablas.push(hoja);
                }
                tabla = entrada.read() >> 10 << 12;
            }
        }
        let bits = permisos.0 | Permisos::VALIDA | Permisos::DE_USUARIO | Permisos::TOCADA;
        // SAFETY: igual que arriba.
        unsafe { entrada_de(tabla, casilla(virtual_, 0)).write(fisica >> 12 << 10 | bits) };
        Some(())
    }

    /// Hace a mano lo que el procesador hace en cada acceso.
    pub fn traducir(&self, virtual_: usize) -> Option<(usize, Permisos)> {
        if virtual_ >> 38 != 0 {
            return None;
        }
        let mut tabla = self.raiz.direccion();
        for nivel in [2, 1, 0] {
            // SAFETY: seguimos entradas válidas escritas por `apuntar`.
            let entrada = unsafe { entrada_de(tabla, casilla(virtual_, nivel)).read() };
            if entrada & Permisos::VALIDA == 0 {
                return None;
            }
            tabla = entrada >> 10 << 12;
            if nivel == 0 {
                return Some((tabla + virtual_ % PAGINA, Permisos(entrada & 0b1110)));
            }
        }
        None
    }

    /// Copia `largo` bytes del programa, si tiene derecho a leerlos.
    pub fn copiar(&self, desde: usize, largo: usize) -> Option<Vec<u8>> {
        let mut copia = Vec::with_capacity(largo);
        for d in desde..desde.checked_add(largo)? {
            let (fisica, permisos) = self.traducir(d)?;
            if !permisos.incluye(Permisos::LEER) {
                return None;
            }
            // SAFETY: es una página del programa o código, y el programa está parado.
            copia.push(unsafe { (fisica as *const u8).read() });
        }
        Some(copia)
    }

    /// El valor que hay que poner en el registro `satp` para usar este espacio.
    pub fn satp(&self) -> usize {
        const SV39: usize = 8 << 60;
        SV39 | self.raiz.direccion() >> 12
    }

    pub fn paginas_propias(&self) -> usize {
        self.datos.len()
    }
}

fn entrada_de(tabla: usize, casilla: usize) -> *mut usize {
    (tabla + casilla * size_of::<usize>()) as *mut usize
}
