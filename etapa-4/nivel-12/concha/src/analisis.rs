use std::fmt;
use std::iter::Peekable;
use std::path::PathBuf;
use std::str::Chars;

/// Un programa con sus argumentos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Orden {
    pub programa: String,
    pub argumentos: Vec<String>,
}

/// Adónde va lo que escribe la última orden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Salida {
    Pantalla,
    Archivo(PathBuf),
    AlFinalDe(PathBuf),
}

/// Lo que se escribe en una línea: una o más órdenes unidas por tuberías.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linea {
    /// Nunca está vacía.
    pub ordenes: Vec<Orden>,
    pub entrada: Option<PathBuf>,
    pub salida: Salida,
    pub en_segundo_plano: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorSintaxis {
    ComillaSinCerrar,
    FaltaOrden,
    FaltaArchivo,
    /// Algo escrito dos veces o en un sitio donde no puede ir.
    FueraDeLugar(&'static str),
}

impl fmt::Display for ErrorSintaxis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ComillaSinCerrar => f.write_str("falta cerrar una comilla"),
            Self::FaltaOrden => f.write_str("falta una orden junto a `|`, `<`, `>` o `&`"),
            Self::FaltaArchivo => f.write_str("falta el nombre del archivo"),
            Self::FueraDeLugar(signo) => write!(f, "`{signo}` está fuera de lugar"),
        }
    }
}

impl std::error::Error for ErrorSintaxis {}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Pieza {
    Palabra(String),
    Tuberia,
    Desde,
    Hacia,
    Anadir,
    Fondo,
}

fn piezas(texto: &str) -> Result<Vec<Pieza>, ErrorSintaxis> {
    let mut letras = texto.chars().peekable();
    let mut salida = Vec::new();
    while let Some(&letra) = letras.peek() {
        let signo = match letra {
            '#' => break,
            '|' => Pieza::Tuberia,
            '<' => Pieza::Desde,
            '>' => Pieza::Hacia,
            '&' => Pieza::Fondo,
            _ if letra.is_whitespace() => {
                letras.next();
                continue;
            }
            _ => {
                salida.push(Pieza::Palabra(palabra(&mut letras)?));
                continue;
            }
        };
        letras.next();
        if signo == Pieza::Hacia && letras.next_if_eq(&'>').is_some() {
            salida.push(Pieza::Anadir);
        } else {
            salida.push(signo);
        }
    }
    Ok(salida)
}

/// Lee una palabra. Lo que va entre comillas es literal, y puede ir pegado a
/// lo demás: `a"b c"d` es una sola palabra.
fn palabra(letras: &mut Peekable<Chars<'_>>) -> Result<String, ErrorSintaxis> {
    let mut salida = String::new();
    while let Some(letra) = letras.next_if(|c| !c.is_whitespace() && !"|<>&".contains(*c)) {
        if letra == '"' || letra == '\'' {
            loop {
                match letras.next() {
                    Some(c) if c == letra => break,
                    Some(c) => salida.push(c),
                    None => return Err(ErrorSintaxis::ComillaSinCerrar),
                }
            }
        } else {
            salida.push(letra);
        }
    }
    Ok(salida)
}

/// Entiende una línea. `None` si está en blanco o solo tiene un comentario.
pub fn analizar(texto: &str) -> Result<Option<Linea>, ErrorSintaxis> {
    let mut piezas = piezas(texto)?.into_iter().peekable();
    if piezas.peek().is_none() {
        return Ok(None);
    }
    let mut palabras: Vec<Vec<String>> = vec![Vec::new()];
    let mut entrada = None;
    let mut salida = Salida::Pantalla;
    let mut en_segundo_plano = false;
    while let Some(pieza) = piezas.next() {
        let mut archivo = || match piezas.next() {
            Some(Pieza::Palabra(p)) => Ok(PathBuf::from(p)),
            _ => Err(ErrorSintaxis::FaltaArchivo),
        };
        match pieza {
            Pieza::Palabra(p) => palabras.last_mut().expect("hay al menos una").push(p),
            Pieza::Tuberia if salida != Salida::Pantalla => {
                return Err(ErrorSintaxis::FueraDeLugar("|"));
            }
            Pieza::Tuberia => palabras.push(Vec::new()),
            Pieza::Desde if entrada.is_some() || palabras.len() > 1 => {
                return Err(ErrorSintaxis::FueraDeLugar("<"));
            }
            Pieza::Desde => entrada = Some(archivo()?),
            Pieza::Hacia | Pieza::Anadir if salida != Salida::Pantalla => {
                return Err(ErrorSintaxis::FueraDeLugar(">"));
            }
            Pieza::Hacia => salida = Salida::Archivo(archivo()?),
            Pieza::Anadir => salida = Salida::AlFinalDe(archivo()?),
            Pieza::Fondo if piezas.peek().is_some() => {
                return Err(ErrorSintaxis::FueraDeLugar("&"));
            }
            Pieza::Fondo => en_segundo_plano = true,
        }
    }
    let ordenes = palabras
        .into_iter()
        .map(|grupo| {
            let mut grupo = grupo.into_iter();
            Some(Orden {
                programa: grupo.next().filter(|p| !p.is_empty())?,
                argumentos: grupo.collect(),
            })
        })
        .collect::<Option<_>>()
        .ok_or(ErrorSintaxis::FaltaOrden)?;
    Ok(Some(Linea {
        ordenes,
        entrada,
        salida,
        en_segundo_plano,
    }))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn linea(texto: &str) -> Linea {
        analizar(texto).unwrap().unwrap()
    }

    #[test]
    fn separa_palabras_y_respeta_comillas() {
        let l = linea(r#"  copiar "Mis cosas"/a.txt  '' b'|'c "#);
        assert_eq!(l.ordenes[0].programa, "copiar");
        assert_eq!(l.ordenes[0].argumentos, ["Mis cosas/a.txt", "", "b|c"]);
    }

    #[test]
    fn entiende_tuberias_y_redirecciones() {
        let l = linea("a 1 <x.txt | b|c 2 >> y.txt &");
        let programas: Vec<_> = l.ordenes.iter().map(|o| o.programa.as_str()).collect();
        assert_eq!(programas, ["a", "b", "c"]);
        assert_eq!(l.entrada, Some("x.txt".into()));
        assert_eq!(l.salida, Salida::AlFinalDe("y.txt".into()));
        assert!(l.en_segundo_plano);
    }

    #[test]
    fn rechaza_lo_incompleto() {
        use ErrorSintaxis::*;
        for (texto, esperado) in [
            ("a \"b", ComillaSinCerrar),
            ("a |", FaltaOrden),
            ("| a", FaltaOrden),
            ("a | | b", FaltaOrden),
            ("> x", FaltaOrden),
            ("&", FaltaOrden),
            ("a >", FaltaArchivo),
            ("a > | b", FaltaArchivo),
            ("a > x | b", FueraDeLugar("|")),
            ("a | b < x", FueraDeLugar("<")),
            ("a > x > y", FueraDeLugar(">")),
            ("a & b", FueraDeLugar("&")),
        ] {
            assert_eq!(analizar(texto), Err(esperado), "{texto}");
        }
    }

    #[test]
    fn ignora_blancos_y_comentarios() {
        assert_eq!(analizar("   "), Ok(None));
        assert_eq!(analizar("# nada"), Ok(None));
        assert_eq!(linea("a # b").ordenes[0].argumentos.len(), 0);
        assert_eq!(linea("a b#c").ordenes[0].argumentos, ["b#c"]);
    }
}
