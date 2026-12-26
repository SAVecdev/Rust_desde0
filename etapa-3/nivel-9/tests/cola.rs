use cola::{Cerrada, Cola, Ejecutor, Fallo, Reglas, Trabajo};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::{Instant, sleep};

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// Hace lo que diga el nombre del trabajo y apunta cuándo empieza cada intento.
#[derive(Clone)]
struct Guion {
    inicio: Instant,
    diario: Arc<Mutex<Vec<(u64, u128)>>>,
    ahora: Arc<AtomicUsize>,
    maximo: Arc<AtomicUsize>,
}

impl Guion {
    fn nuevo() -> Self {
        Self {
            inicio: Instant::now(),
            diario: Arc::default(),
            ahora: Arc::default(),
            maximo: Arc::default(),
        }
    }

    fn diario(&self) -> Vec<(u64, u128)> {
        self.diario.lock().unwrap().clone()
    }

    fn orden(&self) -> Vec<u64> {
        self.diario().iter().map(|(id, _)| *id).collect()
    }
}

impl Ejecutor for Guion {
    async fn ejecutar(&self, t: &Trabajo) -> Result<(), Fallo> {
        self.diario
            .lock()
            .unwrap()
            .push((t.id, self.inicio.elapsed().as_millis()));
        let dentro = self.ahora.fetch_add(1, Ordering::Relaxed) + 1;
        self.maximo.fetch_max(dentro, Ordering::Relaxed);
        sleep(ms(10)).await;
        self.ahora.fetch_sub(1, Ordering::Relaxed);
        match t.nombre.as_str() {
            "eterno" => std::future::pending().await,
            "pánico" => panic!("a propósito"),
            "imposible" => Err(Fallo::Definitivo("no".into())),
            "siempre mal" => Err(Fallo::Temporal("ocupado".into())),
            "a la tercera" if t.intentos < 3 => Err(Fallo::Temporal("ocupado".into())),
            _ => Ok(()),
        }
    }
}

fn reglas() -> Reglas {
    Reglas {
        a_la_vez: 1,
        plazo: ms(500),
        intentos: 4,
        espera: ms(100),
        espera_maxima: ms(250),
        gracia: ms(50),
        ..Reglas::default()
    }
}

fn trabajo(id: u64, prioridad: u8) -> Trabajo {
    Trabajo {
        id,
        prioridad,
        nombre: "bien".into(),
        intentos: 0,
    }
}

#[tokio::test(start_paused = true)]
async fn primero_lo_urgente_y_luego_lo_antiguo() {
    let guion = Guion::nuevo();
    let pendientes = vec![trabajo(1, 5), trabajo(2, 9), trabajo(3, 5), trabajo(4, 9)];
    let informe = Cola::abrir(guion.clone(), reglas(), pendientes)
        .terminar()
        .await;
    assert_eq!(guion.orden(), [2, 4, 1, 3]);
    assert_eq!(informe.hechos, [2, 4, 1, 3]);
}

#[tokio::test(start_paused = true)]
async fn repite_esperando_cada_vez_mas() {
    let guion = Guion::nuevo();
    let cola = Cola::abrir(guion.clone(), reglas(), Vec::new());
    cola.encargar("siempre mal", 5).await.unwrap();
    let informe = cola.terminar().await;
    // Cada intento dura 10. Las esperas son 100, 200 y 250, que es el tope.
    assert_eq!(guion.diario(), [(1, 0), (1, 110), (1, 320), (1, 580)]);
    assert_eq!(informe.fallidos[0].0.intentos, 4);
    assert_eq!(informe.fallidos[0].1, "ocupado");
}

#[tokio::test(start_paused = true)]
async fn lo_pasajero_acaba_bien_y_lo_imposible_no_se_repite() {
    let guion = Guion::nuevo();
    let cola = Cola::abrir(guion.clone(), reglas(), Vec::new());
    cola.encargar("a la tercera", 5).await.unwrap();
    cola.encargar("imposible", 5).await.unwrap();
    let informe = cola.terminar().await;
    assert_eq!(informe.hechos, [1]);
    assert_eq!(informe.fallidos.len(), 1);
    assert_eq!(guion.orden().iter().filter(|id| **id == 2).count(), 1);
}

#[tokio::test(start_paused = true)]
async fn un_panico_o_un_eterno_no_paran_a_los_demas() {
    let cola = Cola::abrir(Guion::nuevo(), reglas(), Vec::new());
    for nombre in ["pánico", "eterno", "bien"] {
        cola.encargar(nombre, 5).await.unwrap();
    }
    let informe = cola.terminar().await;
    assert_eq!(informe.hechos, [3]);
    assert_eq!(informe.fallidos.len(), 2);
}

#[tokio::test(start_paused = true)]
async fn nunca_van_mas_de_los_permitidos() {
    let guion = Guion::nuevo();
    let reglas = Reglas {
        a_la_vez: 3,
        ..reglas()
    };
    let cola = Cola::abrir(guion.clone(), reglas, Vec::new());
    for _ in 0..20 {
        cola.encargar("bien", 5).await.unwrap();
    }
    assert_eq!(cola.terminar().await.hechos.len(), 20);
    assert_eq!(guion.maximo.load(Ordering::Relaxed), 3);
}

#[tokio::test(start_paused = true)]
async fn llena_hace_esperar_a_quien_encarga() {
    let reglas = Reglas {
        capacidad: 2,
        ..reglas()
    };
    let cola = Cola::abrir(Guion::nuevo(), reglas, Vec::new());
    let inicio = Instant::now();
    for _ in 0..10 {
        cola.encargar("bien", 5).await.unwrap();
    }
    assert!(inicio.elapsed() >= ms(50), "{:?}", inicio.elapsed());
    assert_eq!(cola.terminar().await.hechos.len(), 10);
}

#[tokio::test(start_paused = true)]
async fn se_apague_cuando_se_apague_no_se_pierde_ninguno() {
    let nombres = [
        "bien",
        "a la tercera",
        "eterno",
        "imposible",
        "siempre mal",
        "pánico",
    ];
    for momento in (0..1500).step_by(7) {
        let reglas = Reglas {
            a_la_vez: 2,
            ..reglas()
        };
        let cola = Cola::abrir(Guion::nuevo(), reglas, Vec::new());
        for nombre in nombres {
            cola.encargar(nombre, 5).await.unwrap();
        }
        sleep(ms(momento)).await;
        let informe = cola.apagar().await;
        let mut todos: Vec<u64> = informe.hechos.clone();
        todos.extend(informe.fallidos.iter().map(|(t, _)| t.id));
        todos.extend(informe.pendientes.iter().map(|t| t.id));
        todos.sort();
        assert_eq!(todos, [1, 2, 3, 4, 5, 6], "al apagar en {momento} ms");
    }
}

#[tokio::test(start_paused = true)]
async fn lo_pendiente_se_retoma_sin_repetir_numeros() {
    let cola = Cola::abrir(Guion::nuevo(), reglas(), Vec::new());
    for _ in 0..5 {
        cola.encargar("bien", 5).await.unwrap();
    }
    sleep(ms(15)).await;
    let antes = cola.apagar().await;
    assert_eq!(antes.hechos, [1, 2]);

    let cola = Cola::abrir(Guion::nuevo(), reglas(), antes.pendientes);
    assert_eq!(cola.encargar("bien", 5).await, Ok(6));
    assert_eq!(cola.terminar().await.hechos, [3, 4, 5, 6]);
}

#[tokio::test(start_paused = true)]
async fn apagada_no_acepta_mas() {
    let cola = Cola::abrir(Guion::nuevo(), reglas(), Vec::new());
    cola.apagador().cancel();
    sleep(ms(1)).await;
    assert_eq!(cola.encargar("tarde", 5).await, Err(Cerrada));
}

#[tokio::test(start_paused = true)]
async fn lo_aceptado_a_ultima_hora_no_se_olvida() {
    let reglas = Reglas {
        capacidad: 1,
        ..reglas()
    };
    let cola = Cola::abrir(Guion::nuevo(), reglas, Vec::new());
    let mando = cola.apagador();
    let (r, ()) = tokio::join!(
        async {
            let mut aceptados = Vec::new();
            while let Ok(id) = cola.encargar("bien", 5).await {
                aceptados.push(id);
            }
            aceptados
        },
        async {
            sleep(ms(25)).await;
            mando.cancel();
        }
    );
    let informe = cola.terminar().await;
    let mut todos = informe.hechos.clone();
    todos.extend(informe.pendientes.iter().map(|t| t.id));
    todos.sort();
    assert_eq!(todos, r);
}
