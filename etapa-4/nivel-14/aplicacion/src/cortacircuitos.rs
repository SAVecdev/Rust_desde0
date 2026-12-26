use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    /// Todo pasa.
    Cerrado,
    /// Nada pasa hasta esa hora.
    Abierto { hasta: Instant },
    /// Ha pasado una petición de prueba y se espera su resultado.
    Probando,
}

/// Deja de llamar a quien no contesta y le da tiempo para recuperarse.
///
/// Recibe la hora desde fuera, para poder probarlo sin esperar.
#[derive(Debug)]
pub struct Cortacircuitos {
    estado: Estado,
    fallos: u32,
    maximo: u32,
    descanso: Duration,
}

impl Cortacircuitos {
    /// Se abre tras `maximo` fallos seguidos, durante `descanso`.
    pub fn nuevo(maximo: u32, descanso: Duration) -> Self {
        Self {
            estado: Estado::Cerrado,
            fallos: 0,
            maximo,
            descanso,
        }
    }

    pub fn estado(&self) -> Estado {
        self.estado
    }

    /// ¿Se puede llamar ahora? Tras un `true` hay que contar el resultado.
    pub fn permite(&mut self, ahora: Instant) -> bool {
        match self.estado {
            Estado::Cerrado => true,
            Estado::Probando => false,
            Estado::Abierto { hasta } if ahora < hasta => false,
            Estado::Abierto { .. } => {
                self.estado = Estado::Probando;
                true
            }
        }
    }

    pub fn resultado(&mut self, bien: bool, ahora: Instant) {
        if bien {
            self.estado = Estado::Cerrado;
            self.fallos = 0;
            return;
        }
        self.fallos += 1;
        if self.fallos >= self.maximo || self.estado == Estado::Probando {
            self.estado = Estado::Abierto {
                hasta: ahora + self.descanso,
            };
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn se_abre_prueba_y_se_cierra() {
        let t = |s| Instant::now() + Duration::from_secs(s);
        let mut c = Cortacircuitos::nuevo(2, Duration::from_secs(10));
        assert!(c.permite(t(0)));
        c.resultado(false, t(0));
        assert!(c.permite(t(1)), "un fallo suelto no lo abre");
        c.resultado(false, t(1));
        assert!(!c.permite(t(5)));

        // Pasado el descanso, deja pasar solo una.
        assert!(c.permite(t(20)));
        assert!(!c.permite(t(20)));
        c.resultado(false, t(20));
        assert!(!c.permite(t(25)), "la prueba falló: vuelve a descansar");

        assert!(c.permite(t(40)));
        c.resultado(true, t(40));
        assert_eq!(c.estado(), Estado::Cerrado);
        c.resultado(false, t(41));
        assert!(c.permite(t(41)), "la cuenta empieza de cero");
    }
}
