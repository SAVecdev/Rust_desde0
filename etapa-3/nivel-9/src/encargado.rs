use crate::{Ejecutor, Fallo, Reglas, Trabajo};
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::task::{Id, JoinError, JoinSet};
use tokio::time::{Instant, sleep_until, timeout, timeout_at};
use tokio_util::sync::CancellationToken;
use tracing::{debug, info, warn};

/// Lo que ha pasado con cada trabajo.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Informe {
    /// Los que han salido bien, en el orden en que terminaron.
    pub hechos: Vec<u64>,
    /// Los que se han dado por perdidos, con el motivo.
    pub fallidos: Vec<(Trabajo, String)>,
    /// Los que no se han llegado a hacer, por número.
    pub pendientes: Vec<Trabajo>,
}

/// Único dueño del estado de la cola. Los demás le mandan mensajes.
pub(crate) struct Encargado<E> {
    ejecutor: Arc<E>,
    reglas: Reglas,
    entrada: mpsc::Receiver<Trabajo>,
    apagar: CancellationToken,
    /// Primero lo más urgente y, a igualdad, lo más antiguo.
    listos: BTreeMap<(Reverse<u8>, u64), Trabajo>,
    /// Los que esperan para volver a intentarse, por hora.
    esperando: BTreeMap<(Instant, u64), Trabajo>,
    equipo: JoinSet<Result<(), Fallo>>,
    en_marcha: HashMap<Id, Trabajo>,
    informe: Informe,
}

impl<E: Ejecutor> Encargado<E> {
    pub(crate) fn nuevo(
        ejecutor: E,
        reglas: Reglas,
        pendientes: Vec<Trabajo>,
        entrada: mpsc::Receiver<Trabajo>,
        apagar: CancellationToken,
    ) -> Self {
        let mut nuevo = Self {
            ejecutor: Arc::new(ejecutor),
            reglas,
            entrada,
            apagar,
            listos: BTreeMap::new(),
            esperando: BTreeMap::new(),
            equipo: JoinSet::new(),
            en_marcha: HashMap::new(),
            informe: Informe::default(),
        };
        for trabajo in pendientes {
            nuevo.poner(trabajo);
        }
        nuevo
    }

    pub(crate) async fn dirigir(mut self) -> Informe {
        let mut abierta = true;
        loop {
            self.despertar();
            self.repartir();
            let guardados = self.listos.len() + self.esperando.len();
            if !abierta && guardados == 0 && self.equipo.is_empty() {
                return self.informe;
            }
            let hay_sitio = guardados < self.reglas.capacidad;
            let proximo = self.esperando.first_key_value().map(|((hora, _), _)| *hora);

            tokio::select! {
                biased;
                () = self.apagar.cancelled() => return self.recoger().await,
                Some(fin) = self.equipo.join_next_with_id() => self.anotar(fin),
                nuevo = self.entrada.recv(), if abierta && hay_sitio => match nuevo {
                    Some(trabajo) => self.poner(trabajo),
                    None => abierta = false,
                },
                () = sleep_until(proximo.unwrap_or_else(Instant::now)), if proximo.is_some() => {}
            }
        }
    }

    fn poner(&mut self, trabajo: Trabajo) {
        self.listos
            .insert((Reverse(trabajo.prioridad), trabajo.id), trabajo);
    }

    /// Pasa a listos los que ya han esperado bastante.
    fn despertar(&mut self) {
        let ahora = Instant::now();
        while let Some(primero) = self.esperando.first_entry()
            && primero.key().0 <= ahora
        {
            let trabajo = primero.remove();
            self.poner(trabajo);
        }
    }

    /// Lanza trabajos mientras queden manos libres.
    fn repartir(&mut self) {
        while self.equipo.len() < self.reglas.a_la_vez
            && let Some((_, mut trabajo)) = self.listos.pop_first()
        {
            trabajo.intentos += 1;
            debug!(id = trabajo.id, intento = trabajo.intentos, "empieza");
            let ejecutor = Arc::clone(&self.ejecutor);
            let plazo = self.reglas.plazo;
            let copia = trabajo.clone();
            let tarea = self.equipo.spawn(async move {
                timeout(plazo, ejecutor.ejecutar(&copia))
                    .await
                    .unwrap_or_else(|_| Err(Fallo::Temporal(format!("más de {plazo:?}"))))
            });
            self.en_marcha.insert(tarea.id(), trabajo);
        }
    }

    /// Decide qué hacer con un trabajo que ha terminado, bien o mal.
    fn anotar(&mut self, fin: Result<(Id, Result<(), Fallo>), JoinError>) {
        let (tarea, resultado) = match fin {
            Ok(par) => par,
            Err(e) => (e.id(), Err(Fallo::Definitivo(e.to_string()))),
        };
        let trabajo = self
            .en_marcha
            .remove(&tarea)
            .expect("cada tarea tiene su trabajo");
        match resultado {
            Ok(()) => {
                info!(id = trabajo.id, intentos = trabajo.intentos, "hecho");
                self.informe.hechos.push(trabajo.id);
            }
            Err(Fallo::Temporal(motivo)) if trabajo.intentos < self.reglas.intentos => {
                let espera = self.reglas.espera_tras(trabajo.intentos);
                warn!(id = trabajo.id, motivo, ?espera, "se repetirá");
                self.esperando
                    .insert((Instant::now() + espera, trabajo.id), trabajo);
            }
            Err(fallo) => {
                warn!(id = trabajo.id, %fallo, "se da por perdido");
                self.informe.fallidos.push((trabajo, fallo.to_string()));
            }
        }
    }

    /// Apaga: espera un poco a lo que está en marcha y guarda lo demás.
    async fn recoger(mut self) -> Informe {
        self.entrada.close();
        while let Some(trabajo) = self.entrada.recv().await {
            self.poner(trabajo);
        }
        let limite = Instant::now() + self.reglas.gracia;
        while let Ok(Some(fin)) = timeout_at(limite, self.equipo.join_next_with_id()).await {
            self.anotar(fin);
        }

        self.equipo.abort_all();
        while let Some(fin) = self.equipo.join_next_with_id().await {
            match fin {
                Err(e) if e.is_cancelled() => {
                    if let Some(trabajo) = self.en_marcha.remove(&e.id()) {
                        warn!(id = trabajo.id, "cortado a medias");
                        self.informe.pendientes.push(trabajo);
                    }
                }
                fin => self.anotar(fin),
            }
        }
        let guardados = self
            .listos
            .into_values()
            .chain(self.esperando.into_values());
        self.informe.pendientes.extend(guardados);
        self.informe.pendientes.sort_by_key(|t| t.id);
        self.informe
    }
}
