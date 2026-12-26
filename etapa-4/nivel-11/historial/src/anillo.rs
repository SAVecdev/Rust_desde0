use std::fmt;
use std::mem::MaybeUninit;
use std::ptr;

/// Las últimas `N` cosas que se han apuntado, de la más antigua a la más reciente.
///
/// # Invariantes
///
/// 1. `N > 0`, `inicio < N` y `largo <= N`.
/// 2. Los `largo` huecos que empiezan en `inicio`, dando la vuelta al llegar
///    a `N`, contienen un `T` válido del que este historial es dueño.
/// 3. Nadie lee los demás huecos.
pub struct Historial<T, const N: usize> {
    huecos: [MaybeUninit<T>; N],
    inicio: usize,
    largo: usize,
}

impl<T, const N: usize> Historial<T, N> {
    /// Un historial vacío. Con `N = 0` no compila.
    pub const fn nuevo() -> Self {
        const { assert!(N > 0, "un historial necesita al menos un hueco") };
        Self {
            huecos: [const { MaybeUninit::uninit() }; N],
            inicio: 0,
            largo: 0,
        }
    }

    /// Cuántas cosas guarda ahora.
    pub const fn largo(&self) -> usize {
        self.largo
    }

    /// `true` si no guarda nada.
    pub const fn esta_vacio(&self) -> bool {
        self.largo == 0
    }

    /// `true` si la próxima vez que se apunte algo se perderá lo más antiguo.
    pub const fn esta_lleno(&self) -> bool {
        self.largo == N
    }

    /// El hueco que está `i` posiciones después del más antiguo.
    const fn hueco(&self, i: usize) -> usize {
        debug_assert!(i <= N);
        let directo = self.inicio + i;
        if directo >= N { directo - N } else { directo }
    }

    /// Apunta algo. Si estaba lleno, devuelve lo más antiguo, que deja su sitio.
    pub fn apuntar(&mut self, valor: T) -> Option<T> {
        let desplazado = if self.esta_lleno() {
            self.sacar()
        } else {
            None
        };
        let libre = self.hueco(self.largo);
        self.huecos[libre].write(valor);
        self.largo += 1;
        desplazado
    }

    /// Saca lo más antiguo.
    pub fn sacar(&mut self) -> Option<T> {
        if self.esta_vacio() {
            return None;
        }
        let i = self.inicio;
        // Primero se deja de contar con el hueco y después se lee.
        self.inicio = self.hueco(1);
        self.largo -= 1;
        // SAFETY: antes de esta llamada `largo > 0`, así que el hueco `i`
        // contenía un valor (invariante 2). Ya no cuenta como ocupado, por lo
        // que nadie volverá a leerlo y el valor no se duplica.
        Some(unsafe { self.huecos[i].assume_init_read() })
    }

    /// Lo que se apuntó en la posición `i`. La 0 es la más antigua.
    pub fn ver(&self, i: usize) -> Option<&T> {
        if i >= self.largo {
            return None;
        }
        // SAFETY: `i < largo`, así que el hueco está ocupado (invariante 2).
        Some(unsafe { self.huecos[self.hueco(i)].assume_init_ref() })
    }

    /// Lo último que se ha apuntado.
    pub fn ultimo(&self) -> Option<&T> {
        self.ver(self.largo.checked_sub(1)?)
    }

    /// El contenido como dos rebanadas seguidas. La segunda está vacía si no
    /// ha hecho falta dar la vuelta.
    pub fn partes(&self) -> (&[T], &[T]) {
        let (primera, segunda) = self.tramos();
        // SAFETY: `tramos` devuelve exactamente los huecos ocupados
        // (invariante 2), y el préstamo de `self` impide modificarlos.
        unsafe {
            (
                self.huecos[primera].assume_init_ref(),
                self.huecos[segunda].assume_init_ref(),
            )
        }
    }

    /// Los huecos ocupados, en orden.
    fn tramos(&self) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
        let sin_vuelta = (N - self.inicio).min(self.largo);
        (
            self.inicio..self.inicio + sin_vuelta,
            0..self.largo - sin_vuelta,
        )
    }

    /// Lo vacía.
    pub fn limpiar(&mut self) {
        let (primera, segunda) = self.tramos();
        // Si soltar un elemento entra en pánico, el historial ya está vacío:
        // se perderá memoria, pero nadie soltará dos veces lo mismo.
        self.inicio = 0;
        self.largo = 0;
        let base = self.huecos.as_mut_ptr().cast::<T>();
        // SAFETY: eran los huecos ocupados (invariante 2), y al haber puesto
        // `largo` a cero nadie más los leerá. Los dos tramos no se solapan.
        unsafe {
            let segunda = ptr::slice_from_raw_parts_mut(base.add(segunda.start), segunda.len());
            let primera = ptr::slice_from_raw_parts_mut(base.add(primera.start), primera.len());
            ptr::drop_in_place(primera);
            ptr::drop_in_place(segunda);
        }
    }
}

impl<T, const N: usize> Drop for Historial<T, N> {
    fn drop(&mut self) {
        self.limpiar();
    }
}

impl<T, const N: usize> Default for Historial<T, N> {
    fn default() -> Self {
        Self::nuevo()
    }
}

impl<T: Clone, const N: usize> Clone for Historial<T, N> {
    fn clone(&self) -> Self {
        self.iter().cloned().collect()
    }
}

impl<T: fmt::Debug, const N: usize> fmt::Debug for Historial<T, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self).finish()
    }
}

impl<T: PartialEq, const N: usize, const M: usize> PartialEq<Historial<T, M>> for Historial<T, N> {
    fn eq(&self, otro: &Historial<T, M>) -> bool {
        self.iter().eq(otro)
    }
}

impl<T: Eq, const N: usize> Eq for Historial<T, N> {}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn al_llenarse_olvida_lo_mas_antiguo() {
        let mut h: Historial<_, 3> = Historial::nuevo();
        let perdidos: Vec<_> = (1..=5).filter_map(|n| h.apuntar(n)).collect();
        assert_eq!(perdidos, [1, 2]);
        assert_eq!(format!("{h:?}"), "[3, 4, 5]");
        assert_eq!((h.ver(0), h.ultimo(), h.ver(3)), (Some(&3), Some(&5), None));
    }

    #[test]
    fn las_partes_siguen_el_orden() {
        let mut h: Historial<_, 4> = (1..=6).collect();
        assert_eq!(h.partes(), (&[3, 4][..], &[5, 6][..]));
        h.sacar();
        h.sacar();
        assert_eq!(h.partes(), (&[5, 6][..], &[][..]));
    }

    #[test]
    fn suelta_cada_cosa_una_vez() {
        let testigo = Rc::new(());
        let mut h: Historial<_, 3> = Historial::nuevo();
        for _ in 0..5 {
            h.apuntar(Rc::clone(&testigo));
        }
        assert_eq!(Rc::strong_count(&testigo), 4);
        drop(h.sacar());
        assert_eq!(Rc::strong_count(&testigo), 3);
        let copia = h.clone();
        assert_eq!(Rc::strong_count(&testigo), 5);
        h.limpiar();
        assert_eq!(Rc::strong_count(&testigo), 3);
        drop(copia);
        assert_eq!(Rc::strong_count(&testigo), 1);
    }

    #[test]
    fn sobrevive_a_un_panico_al_soltar() {
        struct Quisquilloso {
            falla: bool,
            _testigo: Rc<()>,
        }
        impl Drop for Quisquilloso {
            fn drop(&mut self) {
                assert!(!self.falla, "no quiero irme");
            }
        }
        let testigo = Rc::new(());
        let mut h: Historial<_, 4> = Historial::nuevo();
        for i in 0..4 {
            h.apuntar(Quisquilloso {
                falla: i == 1,
                _testigo: Rc::clone(&testigo),
            });
        }
        let fallo = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| h.limpiar()));
        assert!(fallo.is_err());
        assert!(h.esta_vacio());
        drop(h);
        assert_eq!(Rc::strong_count(&testigo), 1);
    }

    #[test]
    fn funciona_con_tipos_sin_tamano_en_memoria() {
        let mut h: Historial<(), 2> = Historial::nuevo();
        assert_eq!(h.apuntar(()), None);
        assert_eq!(h.apuntar(()), None);
        assert_eq!(h.apuntar(()), Some(()));
        assert_eq!(h.partes().0.len() + h.partes().1.len(), 2);
    }
}
