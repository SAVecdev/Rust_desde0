mod aparcamiento {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ErrorAparcamiento {
        Lleno,
        YaDentro,
        NoEsta,
        MatriculaVacia,
    }

    #[derive(Debug)]
    pub struct Aparcamiento {
        plazas: usize,
        dentro: Vec<String>,
    }

    impl Aparcamiento {
        pub fn nuevo(plazas: usize) -> Self {
            Self {
                plazas,
                dentro: Vec::new(),
            }
        }

        pub fn libres(&self) -> usize {
            self.plazas - self.dentro.len()
        }

        fn posicion(&self, matricula: &str) -> Option<usize> {
            self.dentro.iter().position(|m| m == matricula)
        }

        pub fn entrar(&mut self, matricula: &str) -> Result<usize, ErrorAparcamiento> {
            let matricula = matricula.trim();
            if matricula.is_empty() {
                return Err(ErrorAparcamiento::MatriculaVacia);
            }
            if self.posicion(matricula).is_some() {
                return Err(ErrorAparcamiento::YaDentro);
            }
            if self.libres() == 0 {
                return Err(ErrorAparcamiento::Lleno);
            }
            self.dentro.push(matricula.to_string());
            Ok(self.libres())
        }

        pub fn salir(&mut self, matricula: &str) -> Result<usize, ErrorAparcamiento> {
            let i = self
                .posicion(matricula.trim())
                .ok_or(ErrorAparcamiento::NoEsta)?;
            self.dentro.remove(i);
            Ok(self.libres())
        }
    }
}

use aparcamiento::Aparcamiento;

fn main() {
    let mut p = Aparcamiento::nuevo(2);
    println!("{:?}", p.entrar("1234 ABC"));
    println!("{:?}", p.entrar("1234 ABC"));
    println!("{:?}", p.entrar("5678 DEF"));
    println!("{:?}", p.entrar("9012 GHI"));
    println!("{:?}", p.salir("1234 ABC"));
}

#[cfg(test)]
mod pruebas {
    use super::aparcamiento::{Aparcamiento, ErrorAparcamiento};

    #[test]
    fn entra_y_sale() {
        let mut p = Aparcamiento::nuevo(2);
        assert_eq!(p.entrar("A"), Ok(1));
        assert_eq!(p.salir("A"), Ok(2));
    }

    #[test]
    fn un_rechazo_no_cambia_nada() {
        let mut p = Aparcamiento::nuevo(1);
        assert_eq!(p.entrar("A"), Ok(0));
        assert_eq!(p.entrar("B"), Err(ErrorAparcamiento::Lleno));
        assert_eq!(p.libres(), 0);
        assert_eq!(p.salir("B"), Err(ErrorAparcamiento::NoEsta));
        assert_eq!(p.libres(), 0);
    }

    #[test]
    fn no_se_entra_dos_veces() {
        let mut p = Aparcamiento::nuevo(5);
        assert_eq!(p.entrar("A"), Ok(4));
        assert_eq!(p.entrar(" A "), Err(ErrorAparcamiento::YaDentro));
    }

    #[test]
    fn casos_limite() {
        let mut p = Aparcamiento::nuevo(0);
        assert_eq!(p.entrar("A"), Err(ErrorAparcamiento::Lleno));
        assert_eq!(p.entrar("  "), Err(ErrorAparcamiento::MatriculaVacia));
    }
}
