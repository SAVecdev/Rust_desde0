//! El montículo: lo que hay detrás de `Box` y `Vec`.
//!
//! Es una lista de huecos libres, ordenada por dirección. Cada hueco guarda
//! dentro de sí mismo su tamaño y dónde está el siguiente.
use crate::exclusiva::Exclusiva;
use core::alloc::{GlobalAlloc, Layout};
use core::ptr::{self, NonNull};

const TAMANO: usize = 1024 * 1024;
/// Todo se reparte en múltiplos de esto: lo justo para guardar un `Hueco`.
const PASO: usize = size_of::<Hueco>();

#[repr(C, align(16))]
struct Zona(core::cell::UnsafeCell<[u8; TAMANO]>);
// SAFETY: solo la toca `Lista`, que va dentro de una `Exclusiva`.
unsafe impl Sync for Zona {}
static ZONA: Zona = Zona(core::cell::UnsafeCell::new([0; TAMANO]));

struct Hueco {
    tamano: usize,
    siguiente: Option<NonNull<Hueco>>,
}

pub struct Lista {
    primero: Option<NonNull<Hueco>>,
}
// SAFETY: los punteros señalan a `ZONA`, que no pertenece a ningún hilo.
unsafe impl Send for Lista {}

fn redondear(n: usize) -> usize {
    n.max(1).next_multiple_of(PASO)
}

impl Lista {
    fn reservar(&mut self, pedido: Layout) -> Option<NonNull<u8>> {
        if pedido.align() > PASO {
            return None; // para alineaciones mayores están las páginas
        }
        let quiero = redondear(pedido.size());
        let mut enlace = &mut self.primero;
        loop {
            let mut este = (*enlace)?;
            // SAFETY: todos los huecos de la lista son válidos y solo nuestros.
            let hueco = unsafe { este.as_mut() };
            if hueco.tamano >= quiero {
                hueco.tamano -= quiero;
                let resto = hueco.tamano;
                if resto == 0 {
                    *enlace = hueco.siguiente;
                }
                // Entregamos el final del hueco: así el principio no se mueve.
                // SAFETY: `resto + quiero` es el tamaño que tenía el hueco.
                return Some(unsafe { este.cast::<u8>().add(resto) });
            }
            enlace = &mut hueco.siguiente;
        }
    }

    /// # Safety
    /// `inicio` debe señalar `tamano` bytes de `ZONA` que ya no use nadie.
    unsafe fn devolver(&mut self, inicio: NonNull<u8>, tamano: usize) {
        let nuevo = inicio.cast::<Hueco>();
        let mut enlace = &mut self.primero;
        let mut anterior: Option<NonNull<Hueco>> = None;
        while let Some(mut h) = *enlace {
            if h > nuevo {
                break;
            }
            anterior = Some(h);
            // SAFETY: como en `reservar`.
            enlace = unsafe { &mut h.as_mut().siguiente };
        }
        // SAFETY: el trozo es nuestro, está alineado a PASO y cabe un `Hueco`.
        unsafe {
            nuevo.write(Hueco {
                tamano,
                siguiente: *enlace,
            })
        };
        *enlace = Some(nuevo);
        // Si toca con sus vecinos, los juntamos en uno solo.
        pegar(nuevo);
        if let Some(a) = anterior {
            pegar(a);
        }
    }

    pub fn huecos(&self) -> (usize, usize) {
        let (mut cuantos, mut bytes, mut h) = (0, 0, self.primero);
        while let Some(p) = h {
            // SAFETY: como en `reservar`, y solo leemos.
            let hueco = unsafe { p.as_ref() };
            cuantos += 1;
            bytes += hueco.tamano;
            h = hueco.siguiente;
        }
        (cuantos, bytes)
    }
}

/// Une un hueco con el siguiente si no hay nada entre los dos.
fn pegar(mut h: NonNull<Hueco>) {
    // SAFETY: `h` está en la lista y tenemos la lista en exclusiva.
    let hueco = unsafe { h.as_mut() };
    if let Some(s) = hueco.siguiente
        && h.addr().get() + hueco.tamano == s.addr().get()
    {
        // SAFETY: `s` también está en la lista, y no es `h`.
        let s = unsafe { s.as_ref() };
        hueco.tamano += s.tamano;
        hueco.siguiente = s.siguiente;
    }
}

pub struct Monton(pub Exclusiva<Lista>);

#[global_allocator]
pub static MONTON: Monton = Monton(Exclusiva::new(Lista { primero: None }));

/// Entrega toda la zona a la lista. Se llama una vez, al arrancar.
pub fn preparar() {
    MONTON.0.con(|l| {
        if let Some(inicio) = NonNull::new(ZONA.0.get().cast::<u8>())
            && l.primero.is_none()
        {
            // SAFETY: la zona entera es nuestra y aún no la usa nadie.
            unsafe { l.devolver(inicio, TAMANO) };
        }
    });
}

// SAFETY: cada trozo entregado sale de la lista y no vuelve hasta `dealloc`,
// así que no hay dos dueños del mismo byte.
unsafe impl GlobalAlloc for Monton {
    unsafe fn alloc(&self, pedido: Layout) -> *mut u8 {
        self.0
            .con(|l| l.reservar(pedido))
            .map_or(ptr::null_mut(), NonNull::as_ptr)
    }

    unsafe fn dealloc(&self, p: *mut u8, pedido: Layout) {
        if let Some(p) = NonNull::new(p) {
            // SAFETY: quien llama promete que `p` salió de `alloc` con ese pedido.
            self.0
                .con(|l| unsafe { l.devolver(p, redondear(pedido.size())) });
        }
    }
}
