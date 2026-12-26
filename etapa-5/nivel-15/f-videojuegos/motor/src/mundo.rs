//! Un ECS pequeño: entidades, componentes y consultas.
use std::any::{Any, TypeId};
use std::cell::{Ref, RefCell, RefMut};
use std::collections::HashMap;

/// Un número de casilla y qué vez se usa esa casilla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entidad {
    casilla: u32,
    vez: u32,
}

type Columna<C> = Vec<Option<C>>;

/// Lo que hace falta saber de una columna sin conocer su tipo.
trait CualquierColumna: Any {
    fn vaciar(&mut self, casilla: usize);
    fn como_any(&self) -> &dyn Any;
    fn como_any_mut(&mut self) -> &mut dyn Any;
}
impl<C: 'static> CualquierColumna for Columna<C> {
    fn vaciar(&mut self, casilla: usize) {
        if let Some(c) = self.get_mut(casilla) {
            *c = None;
        }
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
    fn como_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[derive(Default)]
pub struct Mundo {
    /// De cada casilla: por qué vez va y si está ocupada.
    casillas: Vec<(u32, bool)>,
    libres: Vec<u32>,
    /// Una columna por cada tipo de componente.
    columnas: HashMap<TypeId, RefCell<Box<dyn CualquierColumna>>>,
}

impl Mundo {
    pub fn nacer(&mut self) -> Entidad {
        let casilla = self.libres.pop().unwrap_or_else(|| {
            self.casillas.push((0, false));
            self.casillas.len() as u32 - 1
        });
        let (vez, ocupada) = &mut self.casillas[casilla as usize];
        *ocupada = true;
        Entidad { casilla, vez: *vez }
    }

    pub fn vive(&self, e: Entidad) -> bool {
        self.casillas.get(e.casilla as usize) == Some(&(e.vez, true))
    }

    pub fn morir(&mut self, e: Entidad) {
        if !self.vive(e) {
            return;
        }
        self.casillas[e.casilla as usize] = (e.vez + 1, false);
        self.libres.push(e.casilla);
        for columna in self.columnas.values_mut() {
            columna.get_mut().vaciar(e.casilla as usize);
        }
    }

    /// Añade un componente, o cambia el que ya tenía.
    pub fn poner<C: 'static>(&mut self, e: Entidad, componente: C) {
        if !self.vive(e) {
            return;
        }
        let columna = (self.columnas.entry(TypeId::of::<C>()))
            .or_insert_with(|| RefCell::new(Box::new(Columna::<C>::new())));
        if let Some(c) = columna
            .get_mut()
            .como_any_mut()
            .downcast_mut::<Columna<C>>()
        {
            let i = e.casilla as usize;
            if c.len() <= i {
                c.resize_with(i + 1, || None);
            }
            c[i] = Some(componente);
        }
    }

    fn columna<C: 'static>(&self) -> Option<Ref<'_, Columna<C>>> {
        let columna = self.columnas.get(&TypeId::of::<C>())?.borrow();
        Ref::filter_map(columna, |c| c.como_any().downcast_ref()).ok()
    }

    fn columna_mut<C: 'static>(&self) -> Option<RefMut<'_, Columna<C>>> {
        let columna = self.columnas.get(&TypeId::of::<C>())?.borrow_mut();
        RefMut::filter_map(columna, |c| c.como_any_mut().downcast_mut()).ok()
    }

    pub fn leer<C: 'static + Clone>(&self, e: Entidad) -> Option<C> {
        let c = self.columna::<C>()?;
        c.get(e.casilla as usize)
            .filter(|_| self.vive(e))
            .cloned()
            .flatten()
    }

    /// Recorre las entidades que tienen A y B. A se puede cambiar.
    pub fn cada<A: 'static, B: 'static>(&self, mut haz: impl FnMut(Entidad, &mut A, &B)) {
        let (Some(mut a), Some(b)) = (self.columna_mut::<A>(), self.columna::<B>()) else {
            return;
        };
        for (i, (a, b)) in a.iter_mut().zip(b.iter()).enumerate() {
            if let (Some(a), Some(b)) = (a, b) {
                let e = Entidad {
                    casilla: i as u32,
                    vez: self.casillas[i].0,
                };
                haz(e, a, b);
            }
        }
    }

    pub fn cuantas(&self) -> usize {
        self.casillas.iter().filter(|c| c.1).count()
    }
}
