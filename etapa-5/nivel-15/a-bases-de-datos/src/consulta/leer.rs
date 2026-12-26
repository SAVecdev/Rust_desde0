use super::Valor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operador {
    Igual,
    Menor,
    Mayor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Condicion {
    pub columna: String,
    pub operador: Operador,
    pub valor: Valor,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Consulta {
    /// Vacío significa todas.
    pub columnas: Vec<String>,
    pub tabla: String,
    /// Otra tabla y las dos columnas que deben coincidir.
    pub union: Option<(String, String, String)>,
    pub condiciones: Vec<Condicion>,
    pub orden: Option<(String, bool)>,
    pub limite: Option<usize>,
}

/// Separa palabras, signos y textos entre comillas simples.
fn trozos(sql: &str) -> Result<Vec<String>, String> {
    let mut salida = Vec::new();
    let mut resto = sql.trim_start();
    while let Some(c) = resto.chars().next() {
        let largo = match c {
            '\'' => resto[1..].find('\'').ok_or("falta cerrar una comilla")? + 2,
            ',' | '=' | '<' | '>' | '*' => 1,
            _ => resto
                .find(|c: char| c.is_whitespace() || ",=<>*'".contains(c))
                .unwrap_or(resto.len()),
        };
        salida.push(resto[..largo].to_string());
        resto = resto[largo..].trim_start();
    }
    Ok(salida)
}

struct Lector {
    trozos: std::iter::Peekable<std::vec::IntoIter<String>>,
}

impl Lector {
    fn si(&mut self, palabra: &str) -> bool {
        self.trozos
            .next_if(|t| t.eq_ignore_ascii_case(palabra))
            .is_some()
    }

    fn exigir(&mut self, palabra: &str) -> Result<(), String> {
        if self.si(palabra) {
            return Ok(());
        }
        let hay = self.trozos.peek().map_or("el final", String::as_str);
        Err(format!("esperaba {palabra} y encontré {hay}"))
    }

    fn nombre(&mut self) -> Result<String, String> {
        self.trozos
            .next_if(|t| t.starts_with(|c: char| c.is_alphabetic()))
            .ok_or_else(|| {
                format!(
                    "esperaba un nombre y encontré {}",
                    self.trozos.peek().map_or("el final", String::as_str)
                )
            })
    }

    fn valor(&mut self) -> Result<Valor, String> {
        let t = self
            .trozos
            .next()
            .ok_or("esperaba un valor y encontré el final")?;
        match t.strip_prefix('\'') {
            Some(texto) => Ok(Valor::Texto(texto.trim_end_matches('\'').to_string())),
            None => t
                .parse()
                .map(Valor::Numero)
                .map_err(|_| format!("«{t}» no es un número ni un texto entre comillas")),
        }
    }
}

pub(super) fn leer(sql: &str) -> Result<Consulta, String> {
    let mut l = Lector {
        trozos: trozos(sql)?.into_iter().peekable(),
    };
    let mut c = Consulta::default();
    l.exigir("SELECT")?;
    if !l.si("*") {
        c.columnas.push(l.nombre()?);
        while l.si(",") {
            c.columnas.push(l.nombre()?);
        }
    }
    l.exigir("FROM")?;
    c.tabla = l.nombre()?;
    if l.si("JOIN") {
        let otra = l.nombre()?;
        l.exigir("ON")?;
        let a = l.nombre()?;
        l.exigir("=")?;
        c.union = Some((otra, a, l.nombre()?));
    }
    if l.si("WHERE") {
        loop {
            let columna = l.nombre()?;
            let operador = match l.trozos.next().as_deref() {
                Some("=") => Operador::Igual,
                Some("<") => Operador::Menor,
                Some(">") => Operador::Mayor,
                otro => {
                    return Err(format!(
                        "esperaba =, < o > y encontré {}",
                        otro.unwrap_or("el final")
                    ));
                }
            };
            c.condiciones.push(Condicion {
                columna,
                operador,
                valor: l.valor()?,
            });
            if !l.si("AND") {
                break;
            }
        }
    }
    if l.si("ORDER") {
        l.exigir("BY")?;
        c.orden = Some((l.nombre()?, l.si("DESC")));
    }
    if l.si("LIMIT") {
        match l.valor()? {
            Valor::Numero(n) if n >= 0 => c.limite = Some(n as usize),
            v => return Err(format!("LIMIT no admite {v}")),
        }
    }
    match l.trozos.next() {
        None => Ok(c),
        Some(t) => Err(format!("sobra «{t}» al final")),
    }
}
