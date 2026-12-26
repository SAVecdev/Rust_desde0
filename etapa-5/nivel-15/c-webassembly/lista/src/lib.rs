//! Los datos de la lista. No sabe que existe una pantalla.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cosa {
    pub id: u32,
    pub nombre: String,
    pub comprada: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filtro {
    Todas,
    Faltan,
    Compradas,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lista {
    cosas: Vec<Cosa>,
    siguiente: u32,
}

impl Lista {
    /// Añade una cosa. Devuelve `false` si el nombre está vacío o ya estaba.
    pub fn anadir(&mut self, nombre: &str) -> bool {
        let nombre = nombre.trim();
        let repetida = self
            .cosas
            .iter()
            .any(|c| c.nombre.to_lowercase() == nombre.to_lowercase());
        if nombre.is_empty() || repetida {
            return false;
        }
        self.cosas.push(Cosa {
            id: self.siguiente,
            nombre: nombre.to_string(),
            comprada: false,
        });
        self.siguiente += 1;
        true
    }

    pub fn cambiar(&mut self, id: u32) {
        if let Some(c) = self.cosas.iter_mut().find(|c| c.id == id) {
            c.comprada = !c.comprada;
        }
    }

    pub fn quitar(&mut self, id: u32) {
        self.cosas.retain(|c| c.id != id);
    }

    pub fn faltan(&self) -> usize {
        self.cosas.iter().filter(|c| !c.comprada).count()
    }

    pub fn ver(&self, filtro: Filtro) -> Vec<Cosa> {
        let pasa = |c: &&Cosa| match filtro {
            Filtro::Todas => true,
            Filtro::Faltan => !c.comprada,
            Filtro::Compradas => c.comprada,
        };
        self.cosas.iter().filter(pasa).cloned().collect()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_identificadores_no_se_reutilizan() {
        let mut l = Lista::default();
        assert!(l.anadir("pan") && l.anadir(" leche "));
        assert!(!l.anadir("PAN") && !l.anadir("  "));
        l.quitar(1);
        assert!(l.anadir("queso"));
        l.cambiar(0);
        let ids = |f| l.ver(f).iter().map(|c| c.id).collect::<Vec<_>>();
        assert_eq!(
            (
                ids(Filtro::Todas),
                ids(Filtro::Faltan),
                ids(Filtro::Compradas)
            ),
            (vec![0, 2], vec![2], vec![0])
        );
        assert_eq!(l.faltan(), 1);
    }
}
