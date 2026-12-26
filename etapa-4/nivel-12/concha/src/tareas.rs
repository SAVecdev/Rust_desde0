use std::io;
use std::process::Child;

/// Algo que sigue en marcha en segundo plano.
#[derive(Debug)]
pub struct Tarea {
    pub numero: u32,
    pub texto: String,
    hijos: Vec<Child>,
}

impl Tarea {
    /// Pregunta sin esperar. `Some(código)` si ya terminaron todos.
    fn terminada(&mut self) -> io::Result<Option<i32>> {
        let mut codigo = 0;
        for hijo in &mut self.hijos {
            match hijo.try_wait()? {
                Some(estado) => codigo = estado.code().unwrap_or(1),
                None => return Ok(None),
            }
        }
        Ok(Some(codigo))
    }
}

/// Espera a todos y devuelve el código del último.
pub(crate) fn esperar(mut hijos: Vec<Child>) -> io::Result<i32> {
    let mut codigo = 0;
    for hijo in &mut hijos {
        // Sin código: lo terminó una señal. Solo ocurre en Unix.
        codigo = hijo.wait()?.code().unwrap_or(1);
    }
    Ok(codigo)
}

/// Las tareas en segundo plano, con números que no se repiten.
#[derive(Debug, Default)]
pub struct Tareas {
    vivas: Vec<Tarea>,
    ultimo: u32,
}

impl Tareas {
    pub fn anadir(&mut self, texto: String, hijos: Vec<Child>) -> u32 {
        self.ultimo += 1;
        self.vivas.push(Tarea {
            numero: self.ultimo,
            texto,
            hijos,
        });
        self.ultimo
    }

    /// Quita las que han terminado y las devuelve con su código.
    pub fn recoger(&mut self) -> io::Result<Vec<(Tarea, i32)>> {
        let mut acabadas = Vec::new();
        let mut i = 0;
        while i < self.vivas.len() {
            match self.vivas[i].terminada()? {
                Some(codigo) => acabadas.push((self.vivas.remove(i), codigo)),
                None => i += 1,
            }
        }
        Ok(acabadas)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Tarea> {
        self.vivas.iter()
    }

    /// Espera a una y devuelve su código. `None` si no existe.
    pub fn esperar(&mut self, numero: u32) -> io::Result<Option<i32>> {
        match self.sacar(numero) {
            Some(tarea) => esperar(tarea.hijos).map(Some),
            None => Ok(None),
        }
    }

    /// Termina una por la fuerza. `false` si no existe.
    pub fn matar(&mut self, numero: u32) -> io::Result<bool> {
        let Some(mut tarea) = self.sacar(numero) else {
            return Ok(false);
        };
        for hijo in &mut tarea.hijos {
            hijo.kill()?;
        }
        esperar(tarea.hijos)?;
        Ok(true)
    }

    fn sacar(&mut self, numero: u32) -> Option<Tarea> {
        let i = self.vivas.iter().position(|t| t.numero == numero)?;
        Some(self.vivas.remove(i))
    }
}
