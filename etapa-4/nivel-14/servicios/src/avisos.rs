use adaptadores::{Diario, MensajeJson};
use aplicacion::{Avisador, FalloEnvio, Mensaje};
use dominio::Suceso;
use serde_json::{Value, json};
use std::error::Error;
use std::path::Path;

/// Escribe un aviso para el socio por cada suceso que le interesa.
///
/// Los mensajes pueden llegar repetidos. Cada uno se atiende una vez.
#[derive(Debug)]
pub struct Avisos {
    diario: Diario,
    /// El último mensaje atendido.
    ultimo: u64,
    enviados: Vec<(u32, String)>,
}

impl Avisos {
    pub fn abrir(ruta: &Path) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let (diario, lineas) = Diario::abrir(ruta)?;
        let mut avisos = Self {
            diario,
            ultimo: 0,
            enviados: Vec::new(),
        };
        for linea in lineas {
            avisos.aplicar(serde_json::from_str(&linea)?);
        }
        Ok(avisos)
    }

    /// `Ok` si el mensaje queda atendido, ahora o de una vez anterior.
    pub fn recibir(&mut self, mensaje: MensajeJson) -> Result<(), Box<dyn Error + Send + Sync>> {
        if mensaje.id <= self.ultimo {
            return Ok(());
        }
        if mensaje.id != self.ultimo + 1 {
            return Err(format!("esperaba el mensaje {}", self.ultimo + 1).into());
        }
        // El aviso y el número del mensaje van en la misma línea.
        self.diario.anadir(&serde_json::to_string(&mensaje)?)?;
        self.aplicar(mensaje);
        Ok(())
    }

    fn aplicar(&mut self, mensaje: MensajeJson) {
        self.ultimo = mensaje.id;
        // De un suceso que no conocemos solo hay que recordar que pasó.
        self.enviados
            .extend(Suceso::try_from(mensaje.suceso).ok().and_then(redactar));
    }

    /// Los avisos enviados a un socio, del más antiguo al más reciente.
    pub fn de(&self, socio: u32) -> impl Iterator<Item = &str> {
        self.enviados
            .iter()
            .filter(move |(s, _)| *s == socio)
            .map(|(_, texto)| texto.as_str())
    }

    pub fn responder(&mut self, peticion: Value) -> Value {
        if peticion["orden"] == "avisos" {
            let socio = peticion["socio"].as_u64().unwrap_or(0);
            let textos: Vec<&str> = u32::try_from(socio)
                .map(|s| self.de(s).collect())
                .unwrap_or_default();
            return json!({ "avisos": textos });
        }
        let resultado = serde_json::from_value(peticion)
            .map_err(Into::into)
            .and_then(|mensaje| self.recibir(mensaje));
        match resultado {
            Ok(()) => json!({ "ok": true }),
            Err(e) => json!({ "error": e.to_string() }),
        }
    }
}

fn redactar(suceso: Suceso) -> Option<(u32, String)> {
    match suceso {
        Suceso::Prestado { socio, isbn, vence } => Some((
            socio.0,
            format!(
                "Te has llevado {isbn}. Devuélvelo antes del día {}.",
                vence.0
            ),
        )),
        Suceso::Renovado { socio, isbn, vence } => {
            Some((socio.0, format!("Has renovado {isbn} hasta el {vence}.")))
        }
        Suceso::Devuelto {
            socio,
            isbn,
            dias_tarde: tarde @ 1..,
        } => Some((
            socio.0,
            format!("Gracias por devolver {isbn}, con {tarde} días de retraso."),
        )),
        Suceso::Devuelto { .. } => None,
    }
}

/// En el mismo proceso, avisar es una llamada.
impl Avisador for Avisos {
    fn enviar(&mut self, mensaje: &Mensaje) -> Result<(), FalloEnvio> {
        self.recibir(mensaje.into()).map_err(FalloEnvio)
    }
}
