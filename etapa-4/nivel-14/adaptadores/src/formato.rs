//! Cómo viajan y se guardan los datos. Está separado del dominio para que
//! cambiar una regla no cambie los archivos, ni al revés.

use aplicacion::Mensaje;
use dominio::{Dia, Isbn, IsbnIncorrecto, Prestamo, Socio, SocioId, Suceso};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MensajeJson {
    pub id: u64,
    #[serde(flatten)]
    pub suceso: SucesoJson,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum SucesoJson {
    Prestado {
        socio: u32,
        isbn: String,
        vence: u32,
    },
    Renovado {
        socio: u32,
        isbn: String,
        vence: u32,
    },
    Devuelto {
        socio: u32,
        isbn: String,
        dias_tarde: u32,
    },
    /// Un tipo que esta versión no conoce todavía.
    #[serde(other)]
    Desconocido,
}

/// El texto es JSON correcto, pero no describe algo que conozcamos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoSeEntiende(pub String);

impl fmt::Display for NoSeEntiende {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no se entiende: {}", self.0)
    }
}

impl std::error::Error for NoSeEntiende {}

impl From<IsbnIncorrecto> for NoSeEntiende {
    fn from(e: IsbnIncorrecto) -> Self {
        Self(e.to_string())
    }
}

impl From<Suceso> for SucesoJson {
    fn from(suceso: Suceso) -> Self {
        match suceso {
            Suceso::Prestado { socio, isbn, vence } => Self::Prestado {
                socio: socio.0,
                isbn: isbn.to_string(),
                vence: vence.0,
            },
            Suceso::Renovado { socio, isbn, vence } => Self::Renovado {
                socio: socio.0,
                isbn: isbn.to_string(),
                vence: vence.0,
            },
            Suceso::Devuelto {
                socio,
                isbn,
                dias_tarde,
            } => Self::Devuelto {
                socio: socio.0,
                isbn: isbn.to_string(),
                dias_tarde,
            },
        }
    }
}

impl TryFrom<SucesoJson> for Suceso {
    type Error = NoSeEntiende;

    fn try_from(suceso: SucesoJson) -> Result<Self, NoSeEntiende> {
        Ok(match suceso {
            SucesoJson::Prestado { socio, isbn, vence } => Self::Prestado {
                socio: SocioId(socio),
                isbn: isbn.parse()?,
                vence: Dia(vence),
            },
            SucesoJson::Renovado { socio, isbn, vence } => Self::Renovado {
                socio: SocioId(socio),
                isbn: isbn.parse()?,
                vence: Dia(vence),
            },
            SucesoJson::Devuelto {
                socio,
                isbn,
                dias_tarde,
            } => Self::Devuelto {
                socio: SocioId(socio),
                isbn: isbn.parse()?,
                dias_tarde,
            },
            SucesoJson::Desconocido => return Err(NoSeEntiende("suceso desconocido".into())),
        })
    }
}

impl From<&Mensaje> for MensajeJson {
    fn from(m: &Mensaje) -> Self {
        Self {
            id: m.id,
            suceso: m.suceso.into(),
        }
    }
}

/// Una línea del almacén: un cambio entero.
#[derive(Serialize, Deserialize)]
#[serde(tag = "que", rename_all = "snake_case")]
pub(crate) enum Cambio {
    Guardado {
        socio: u32,
        prestamos: Vec<PrestamoJson>,
        suceso: Option<MensajeJson>,
    },
    Entregado {
        hasta: u64,
    },
}

#[derive(Serialize, Deserialize)]
pub(crate) struct PrestamoJson {
    isbn: String,
    vence: u32,
    /// Se añadió después. Las líneas antiguas no lo tienen.
    #[serde(default)]
    renovado: bool,
}

impl From<&Prestamo> for PrestamoJson {
    fn from(p: &Prestamo) -> Self {
        Self {
            isbn: p.isbn.to_string(),
            vence: p.vence.0,
            renovado: p.renovado,
        }
    }
}

pub(crate) fn socio(id: u32, prestamos: Vec<PrestamoJson>) -> Result<Socio, NoSeEntiende> {
    let prestamos = prestamos
        .into_iter()
        .map(|p| {
            Ok(Prestamo {
                isbn: p.isbn.parse::<Isbn>()?,
                vence: Dia(p.vence),
                renovado: p.renovado,
            })
        })
        .collect::<Result<_, NoSeEntiende>>()?;
    Ok(Socio::recuperar(SocioId(id), prestamos))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_formato_no_cambia_sin_querer() {
        let socio = SocioId(1);
        let isbn = "9780306406157".parse().unwrap();
        let vence = Dia(121);
        let casos = [
            (
                Suceso::Prestado { socio, isbn, vence },
                r#"{"id":7,"tipo":"prestado","socio":1,"isbn":"9780306406157","vence":121}"#,
            ),
            (
                Suceso::Renovado { socio, isbn, vence },
                r#"{"id":7,"tipo":"renovado","socio":1,"isbn":"9780306406157","vence":121}"#,
            ),
            (
                Suceso::Devuelto {
                    socio,
                    isbn,
                    dias_tarde: 2,
                },
                r#"{"id":7,"tipo":"devuelto","socio":1,"isbn":"9780306406157","dias_tarde":2}"#,
            ),
        ];
        for (suceso, esperado) in casos {
            let mensaje = MensajeJson::from(&Mensaje { id: 7, suceso });
            assert_eq!(serde_json::to_string(&mensaje).unwrap(), esperado);
        }
    }

    #[test]
    fn se_leen_mensajes_de_otras_versiones() {
        // Un campo nuevo se ignora y un tipo nuevo no rompe la lectura.
        let m: MensajeJson = serde_json::from_str(
            r#"{"id":1,"tipo":"devuelto","socio":1,"isbn":"9780306406157","dias_tarde":0,"sala":3}"#,
        )
        .unwrap();
        assert!(Suceso::try_from(m.suceso).is_ok());
        let m: MensajeJson =
            serde_json::from_str(r#"{"id":2,"tipo":"reservado","socio":1}"#).unwrap();
        assert_eq!(m.suceso, SucesoJson::Desconocido);
    }

    #[test]
    fn un_prestamo_antiguo_no_estaba_renovado() {
        let p: PrestamoJson =
            serde_json::from_str(r#"{"isbn":"9780306406157","vence":9}"#).unwrap();
        assert!(!p.renovado);
    }
}
