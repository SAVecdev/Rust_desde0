//! El planificador: reparte el procesador entre programas que no se fían unos de otros.
use crate::exclusiva::Exclusiva;
use crate::paginas::{self, Espacio, PAGINA, Permisos};
use crate::trampa::{self, A0, A1, A7, Causa, Marco, SP};
use crate::usuario::{NO, Peticion};
use crate::{consola::CONSOLA, escribe, linea, maquina, reloj};
use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::vec::Vec;

/// La pila de **todos** los programas está en la misma dirección.
pub const FIN_PILA: usize = 0x4000_0000;
const PAGINAS_DE_PILA: usize = 16;
const TURNO_MS: u64 = 10;
/// Lo más largo que se puede escribir de una vez.
const TOPE_ESCRITURA: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Estado {
    Lista,
    Dormida { hasta: u64 },
    EsperaTecla,
}

struct Tarea {
    numero: usize,
    nombre: &'static str,
    marco: Marco,
    espacio: Espacio,
    estado: Estado,
    turnos: u32,
}

/// Un programa que el núcleo sabe lanzar.
pub type Programa = (&'static str, fn() -> !);

struct Planificador {
    catalogo: &'static [Programa],
    /// En orden de turno. Las cajas evitan mover los marcos.
    tareas: VecDeque<Box<Tarea>>,
    /// La que ocupa ahora el procesador, si hay alguna.
    actual: Option<Box<Tarea>>,
    /// Lo que se hace cuando no hay nada que hacer.
    reposo: Marco,
    teclas: VecDeque<u8>,
    siguiente_numero: usize,
}

static PLAN: Exclusiva<Planificador> = Exclusiva::new(Planificador {
    catalogo: &[],
    tareas: VecDeque::new(),
    actual: None,
    reposo: Marco::VACIO,
    teclas: VecDeque::new(),
    siguiente_numero: 1,
});

impl Tarea {
    fn nueva(numero: usize, (nombre, programa): Programa) -> Option<Self> {
        let mut espacio = Espacio::nuevo()?;
        espacio.estrenar(FIN_PILA - PAGINA, Permisos::LEER | Permisos::ESCRIBIR)?;
        let mut marco = Marco::VACIO;
        marco.pc = programa as *const () as usize;
        marco.x[SP] = FIN_PILA;
        // Sin privilegios (bits 11 y 12 a cero) y con interrupciones al volver (bit 7).
        marco.estado = 1 << 7;
        marco.satp = espacio.satp();
        Some(Self {
            numero,
            nombre,
            marco,
            espacio,
            estado: Estado::Lista,
            turnos: 0,
        })
    }

    /// Si el fallo es que la pila se queda corta, le damos otra página.
    fn crecer_pila(&mut self, direccion: usize) -> bool {
        let zona = FIN_PILA - PAGINAS_DE_PILA * PAGINA..FIN_PILA;
        zona.contains(&direccion)
            && self.espacio.traducir(direccion).is_none()
            && self
                .espacio
                .estrenar(
                    direccion & !(PAGINA - 1),
                    Permisos::LEER | Permisos::ESCRIBIR,
                )
                .is_some()
    }
}

impl Planificador {
    fn lanzar(&mut self, nombre: &str) -> Option<usize> {
        let programa = *self.catalogo.iter().find(|(n, _)| *n == nombre)?;
        let tarea = Tarea::nueva(self.siguiente_numero, programa)?;
        self.siguiente_numero += 1;
        let numero = tarea.numero;
        self.tareas.push_back(Box::new(tarea));
        Some(numero)
    }

    /// Guarda lo que se estaba haciendo y elige lo siguiente.
    fn cambiar(&mut self, marco: &mut Marco) {
        match self.actual.take() {
            Some(mut t) => {
                t.marco = *marco;
                self.tareas.push_back(t);
            }
            None => self.reposo = *marco,
        }
        self.elegir(marco);
    }

    fn elegir(&mut self, marco: &mut Marco) {
        self.despertar();
        let lista = self.tareas.iter().position(|t| t.estado == Estado::Lista);
        self.actual = lista.and_then(|i| self.tareas.remove(i));
        *marco = match &mut self.actual {
            Some(t) => {
                t.turnos += 1;
                t.marco
            }
            None => self.reposo,
        };
    }

    fn despertar(&mut self) {
        let ahora = reloj::ms();
        for t in &mut self.tareas {
            match t.estado {
                Estado::Dormida { hasta } if hasta <= ahora => t.estado = Estado::Lista,
                Estado::EsperaTecla => {
                    if let Some(tecla) = self.teclas.pop_front() {
                        t.marco.x[A0] = usize::from(tecla);
                        t.estado = Estado::Lista;
                    }
                }
                _ => {}
            }
        }
    }

    /// Deja de ejecutar la tarea actual y suelta todo lo que tenía.
    fn terminar(&mut self, marco: &mut Marco) {
        self.actual = None;
        self.elegir(marco);
    }

    fn llamada(&mut self, marco: &mut Marco) {
        marco.pc += 4; // al volver, la instrucción que sigue a `ecall`
        let (a, b) = (marco.x[A0], marco.x[A1]);
        let Some(actual) = &mut self.actual else {
            return;
        };
        let respuesta = match Peticion::desde(marco.x[A7]) {
            Some(Peticion::Escribir) if b <= TOPE_ESCRITURA => match actual.espacio.copiar(a, b) {
                Some(bytes) => {
                    CONSOLA.con(|c| bytes.iter().for_each(|&b| c.byte(b)));
                    b
                }
                None => NO,
            },
            Some(Peticion::Lanzar) if b <= 32 => {
                let nombre = actual.espacio.copiar(a, b);
                let nombre = nombre.as_deref().and_then(|n| str::from_utf8(n).ok());
                nombre.and_then(|n| self.lanzar(n)).unwrap_or(NO)
            }
            Some(Peticion::Parar) => {
                let antes = self.tareas.len();
                self.tareas.retain(|t| t.numero != a);
                if self.tareas.len() < antes { 0 } else { NO }
            }
            Some(Peticion::Informe) => {
                self.informe();
                0
            }
            Some(Peticion::Apagar) => maquina::apagar(a as u16),
            Some(Peticion::Salir) => return self.terminar(marco),
            Some(espera @ (Peticion::Ceder | Peticion::Dormir | Peticion::Tecla)) => {
                actual.estado = match espera {
                    Peticion::Dormir => Estado::Dormida {
                        hasta: reloj::ms().saturating_add(a as u64),
                    },
                    Peticion::Tecla => Estado::EsperaTecla,
                    _ => Estado::Lista,
                };
                marco.x[A0] = 0;
                return self.cambiar(marco);
            }
            _ => NO,
        };
        marco.x[A0] = respuesta;
    }

    fn fallo(&mut self, causa: Causa, marco: &mut Marco) {
        let Some(actual) = &mut self.actual else {
            trampa::contar_y_apagar(causa, marco);
            return;
        };
        if let Causa::Leer(d) | Causa::Escribir(d) = causa
            && actual.crecer_pila(d)
        {
            return; // la misma instrucción se repite, y ahora funciona
        }
        linea!(
            "[núcleo] paro {} ({}): {causa}",
            actual.nombre,
            actual.numero
        );
        self.terminar(marco);
    }

    fn informe(&self) {
        linea!("nº  programa    turnos  páginas  estado");
        for t in self.actual.iter().chain(&self.tareas) {
            let paginas = t.espacio.paginas_propias();
            escribe!(
                "{:<3} {:<11} {:>6}  {paginas:>7}  ",
                t.numero,
                t.nombre,
                t.turnos
            );
            match t.estado {
                _ if self.actual.as_ref().is_some_and(|a| a.numero == t.numero) => {
                    linea!("en marcha")
                }
                Estado::Lista => linea!("lista"),
                Estado::Dormida { .. } => linea!("dormida"),
                Estado::EsperaTecla => linea!("espera una tecla"),
            }
        }
    }
}

fn atender(causa: Causa, marco: &mut Marco) {
    if !marco.viene_de_usuario() && !matches!(causa, Causa::Reloj | Causa::Periferico) {
        trampa::contar_y_apagar(causa, marco); // un fallo del propio núcleo no se perdona
    }
    PLAN.con(|p| match causa {
        Causa::Reloj => {
            reloj::alarma(TURNO_MS);
            p.cambiar(marco);
        }
        Causa::Periferico => {
            avisos::atender(|| {
                while let Some(t) = CONSOLA.con(|c| c.tecla()) {
                    p.teclas.push_back(t);
                }
            });
            p.despertar();
        }
        Causa::Llamada => p.llamada(marco),
        otra => p.fallo(otra, marco),
    });
}

/// El repartidor de avisos de los periféricos (PLIC).
mod avisos {
    use core::arch::asm;
    const PLIC: usize = 0x0c00_0000;
    const PUERTO_SERIE: u32 = 10;
    const PRIORIDAD: *mut u32 = (PLIC + 4 * PUERTO_SERIE as usize) as *mut u32;
    const PERMITIDOS: *mut u32 = (PLIC + 0x2000) as *mut u32;
    const UMBRAL: *mut u32 = (PLIC + 0x20_0000) as *mut u32;
    const RECOGER: *mut u32 = (PLIC + 0x20_0004) as *mut u32;

    pub fn preparar() {
        // SAFETY: son los registros del PLIC de la máquina `virt`. El bit 11 de
        // `mie` permite las interrupciones de los periféricos.
        unsafe {
            PRIORIDAD.write_volatile(1);
            PERMITIDOS.write_volatile(1 << PUERTO_SERIE);
            UMBRAL.write_volatile(0);
            asm!("csrs mie, {}", in(reg) 1 << 11);
        }
    }

    pub fn atender(trabajo: impl FnOnce()) {
        // SAFETY: leer RECOGER dice quién avisa, y escribirlo dice que ya está.
        unsafe {
            let quien = RECOGER.read_volatile();
            trabajo();
            RECOGER.write_volatile(quien);
        }
    }
}

/// Lanza `primeros` y reparte el procesador mientras quede alguna tarea.
pub fn repartir(catalogo: &'static [Programa], primeros: &[&str]) {
    PLAN.con(|p| {
        p.catalogo = catalogo;
        for nombre in primeros {
            assert!(p.lanzar(nombre).is_some(), "no puedo lanzar {nombre}");
        }
    });
    trampa::instalar(atender);
    CONSOLA.con(|c| c.avisar_teclas());
    avisos::preparar();
    reloj::alarma(TURNO_MS);
    maquina::con_interrupciones();
    while quedan() {
        maquina::esperar();
    }
    maquina::sin_interrupciones();
}

fn quedan() -> bool {
    PLAN.con(|p| !p.tareas.is_empty())
}

/// Cuántas páginas libres hay ahora mismo.
pub fn paginas_libres() -> usize {
    paginas::libres()
}

/// Los números de las tareas vivas.
pub fn vivas() -> Vec<usize> {
    PLAN.con(|p| p.actual.iter().chain(&p.tareas).map(|t| t.numero).collect())
}
