use aplicacion::{Almacen, Avisador, Biblioteca, Cortacircuitos, Error, Reparto};
use dominio::{Dia, Isbn, SocioId, Suceso};
use serde_json::{Value, json};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// El día de hoy, en hora universal.
pub fn hoy() -> Dia {
    let desde = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    Dia((desde.as_secs() / 86_400) as u32)
}

/// Traduce una petición a un caso de uso, y su resultado a una respuesta.
pub fn responder<A: Almacen>(
    biblioteca: &Mutex<Biblioteca<A>>,
    hoy: Dia,
    peticion: &Value,
) -> Value {
    let Some(socio) = peticion["socio"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .map(SocioId)
    else {
        return rechazo("peticion", "falta el número de socio");
    };
    let isbn = || peticion["isbn"].as_str().unwrap_or("").parse::<Isbn>();
    let mut b = biblioteca
        .lock()
        .expect("ningún hilo entra en pánico con ella");
    let resultado = match (peticion["orden"].as_str().unwrap_or(""), isbn()) {
        ("alta", _) => b.alta(socio).map(|()| json!({ "ok": true })),
        ("socio", _) => b.socio(socio).map(|s| {
            let libros: Vec<Value> = s
                .prestamos()
                .iter()
                .map(|p| json!({ "isbn": p.isbn.to_string(), "vence": p.vence.0 }))
                .collect();
            json!({ "libros": libros })
        }),
        ("prestar", Ok(isbn)) => b.prestar(socio, isbn, hoy).map(describir),
        ("renovar", Ok(isbn)) => b.renovar(socio, isbn, hoy).map(describir),
        ("devolver", Ok(isbn)) => b.devolver(socio, isbn, hoy).map(describir),
        ("prestar" | "renovar" | "devolver", Err(e)) => return rechazo("peticion", &e.to_string()),
        (otra, _) => return rechazo("peticion", &format!("no conozco la orden `{otra}`")),
    };
    resultado.unwrap_or_else(|e| match e {
        // El detalle es para nosotros, no para quien pregunta.
        Error::Almacen(e) => {
            eprintln!("prestamos: {e}");
            rechazo("interno", "ahora no podemos, inténtalo más tarde")
        }
        otro => rechazo("negativa", &otro.to_string()),
    })
}

fn describir(suceso: Suceso) -> Value {
    match suceso {
        Suceso::Prestado { vence, .. } | Suceso::Renovado { vence, .. } => {
            json!({ "vence": vence.0 })
        }
        Suceso::Devuelto { dias_tarde, .. } => json!({ "dias_tarde": dias_tarde }),
    }
}

fn rechazo(clase: &str, motivo: &str) -> Value {
    json!({ "error": motivo, "clase": clase })
}

/// Entrega los avisos pendientes mientras viva el programa.
pub fn repartir_siempre<A: Almacen>(
    biblioteca: &Mutex<Biblioteca<A>>,
    avisador: &mut dyn Avisador,
    pausa: Duration,
) -> ! {
    let mut corte = Cortacircuitos::nuevo(3, pausa * 20);
    loop {
        if corte.permite(Instant::now()) {
            let resultado = repartir_uno(biblioteca, avisador);
            corte.resultado(resultado.is_ok(), Instant::now());
            match resultado {
                Ok(true) => continue, // puede haber más
                Ok(false) => {}
                Err(Reparto::Envio(e)) => eprintln!("prestamos: {e}"),
                Err(Reparto::Almacen(e)) => eprintln!("prestamos: {e}"),
            }
        }
        thread::sleep(pausa);
    }
}

/// Entrega un aviso, sin retener la biblioteca mientras espera a la red.
fn repartir_uno<A: Almacen>(
    biblioteca: &Mutex<Biblioteca<A>>,
    avisador: &mut dyn Avisador,
) -> Result<bool, Reparto> {
    let bloquear = || {
        biblioteca
            .lock()
            .expect("ningún hilo entra en pánico con ella")
    };
    let siguiente = bloquear()
        .almacen()
        .pendientes(1)
        .map_err(Reparto::Almacen)?
        .pop();
    let Some(mensaje) = siguiente else {
        return Ok(false);
    };
    avisador.enviar(&mensaje).map_err(Reparto::Envio)?;
    bloquear()
        .almacen_mut()
        .entregado(mensaje.id)
        .map_err(Reparto::Almacen)?;
    Ok(true)
}
