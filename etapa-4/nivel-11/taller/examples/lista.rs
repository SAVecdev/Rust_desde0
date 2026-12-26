use std::alloc::{self, Layout};
use std::ops::{Deref, DerefMut};
use std::ptr::{self, NonNull};
use std::slice;

pub struct Lista<T> {
    puntero: NonNull<T>,
    capacidad: usize,
    largo: usize,
}

impl<T> Lista<T> {
    pub const fn nueva() -> Self {
        // Un tipo sin tamaño nunca necesita sitio: caben todos los que quieras.
        let capacidad = if size_of::<T>() == 0 { usize::MAX } else { 0 };
        Self {
            puntero: NonNull::dangling(),
            capacidad,
            largo: 0,
        }
    }

    fn crecer(&mut self) {
        assert!(size_of::<T>() != 0, "demasiados elementos");
        let nueva = if self.capacidad == 0 {
            4
        } else {
            self.capacidad * 2
        };
        let forma = Layout::array::<T>(nueva).expect("lista demasiado grande");
        let bloque = if self.capacidad == 0 {
            // SAFETY: `T` ocupa más de cero bytes y `nueva` es mayor que cero.
            unsafe { alloc::alloc(forma) }
        } else {
            let vieja = Layout::array::<T>(self.capacidad).expect("ya cupo antes");
            // SAFETY: el bloque se pidió aquí mismo con la forma `vieja`
            // (invariante 1), y `Layout::array` ha comprobado el tamaño nuevo.
            unsafe { alloc::realloc(self.puntero.as_ptr().cast(), vieja, forma.size()) }
        };
        let Some(puntero) = NonNull::new(bloque.cast::<T>()) else {
            alloc::handle_alloc_error(forma);
        };
        self.puntero = puntero;
        self.capacidad = nueva;
    }

    pub fn poner(&mut self, valor: T) {
        if self.largo == self.capacidad {
            self.crecer();
        }
        // SAFETY: `largo < capacidad`, así que el hueco es nuestro y está
        // libre. `write` no intenta soltar lo que hubiera antes.
        unsafe { self.puntero.add(self.largo).write(valor) };
        self.largo += 1;
    }

    pub fn sacar(&mut self) -> Option<T> {
        self.largo = self.largo.checked_sub(1)?;
        // SAFETY: ese hueco tenía un valor (invariante 3) y acaba de quedar
        // fuera de `largo`: nadie más lo leerá.
        Some(unsafe { self.puntero.add(self.largo).read() })
    }
}

impl<T> Deref for Lista<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        // SAFETY: los primeros `largo` huecos tienen valor (invariante 3).
        unsafe { slice::from_raw_parts(self.puntero.as_ptr(), self.largo) }
    }
}

impl<T> DerefMut for Lista<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        // SAFETY: como en `deref`, y `&mut self` garantiza la exclusiva.
        unsafe { slice::from_raw_parts_mut(self.puntero.as_ptr(), self.largo) }
    }
}

impl<T> Drop for Lista<T> {
    fn drop(&mut self) {
        // SAFETY: son los valores vivos, y no se volverán a usar.
        unsafe { ptr::drop_in_place(&raw mut **self) };
        if self.capacidad != 0 && size_of::<T>() != 0 {
            let forma = Layout::array::<T>(self.capacidad).expect("ya cupo antes");
            // SAFETY: el bloque se pidió con esta forma (invariante 1).
            unsafe { alloc::dealloc(self.puntero.as_ptr().cast(), forma) };
        }
    }
}

// SAFETY: la lista es dueña única de sus valores, igual que un `Box`.
unsafe impl<T: Send> Send for Lista<T> {}
// SAFETY: con `&Lista<T>` solo se consiguen `&T`.
unsafe impl<T: Sync> Sync for Lista<T> {}

fn main() {
    let mut l = Lista::nueva();
    for palabra in ["uno", "dos", "tres", "cuatro", "cinco"] {
        l.poner(palabra.to_string());
    }
    println!("{:?} de {}", l.sacar(), l.capacidad);
    l.sort();
    println!("{:?} {:?}", &l[..], l.iter().map(|s| s.len()).max());
    let mut nadas = Lista::nueva();
    nadas.poner(());
    nadas.poner(());
    println!("{}", nadas.len());
}
