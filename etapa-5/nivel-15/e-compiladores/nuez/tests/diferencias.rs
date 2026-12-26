//! Inventa programas y comprueba que todos los caminos dan lo mismo.
use nuez::maquina::{Fallo, ensamblar};
use nuez::nativo::EnMemoria;
use nuez::{analizar, optimiza};
use std::fmt::Write;

/// Números al azar que se repiten con la misma semilla.
struct Azar(u64);
impl Azar {
    fn hasta(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as usize % n
    }
}

/// Escribe programas correctos y que siempre terminan.
struct Inventor {
    azar: Azar,
    texto: String,
    /// Las variables que se pueden leer.
    variables: Vec<String>,
    /// Cuántas de ellas se pueden cambiar: los contadores de bucle, no.
    hechas: usize,
}

impl Inventor {
    fn entero(&mut self, hondo: usize) -> String {
        let n = self.azar.hasta(if hondo == 0 { 2 } else { 9 });
        match n {
            0 => ["0", "1", "2", "7", "-1", "9223372036854775807", "-3"][self.azar.hasta(7)].into(),
            1 => match self.azar.hasta(self.variables.len() + 1) {
                0 => "5".into(),
                i => self.variables[i - 1].clone(),
            },
            2..=5 => {
                let op = ["+", "-", "*"][self.azar.hasta(3)];
                format!(
                    "({} {op} {})",
                    self.entero(hondo - 1),
                    self.entero(hondo - 1)
                )
            }
            6 => {
                // El divisor es impar, así que nunca es cero.
                let op = ["/", "%"][self.azar.hasta(2)];
                format!(
                    "({} {op} ({} * 2 + 1))",
                    self.entero(hondo - 1),
                    self.entero(hondo - 1)
                )
            }
            7 => format!(
                "ayuda({}, {})",
                self.entero(hondo - 1),
                self.entero(hondo - 1)
            ),
            _ => format!(
                "si {} {{ {} }} sino {{ {} }}",
                self.logico(hondo - 1),
                self.entero(hondo - 1),
                self.entero(hondo - 1)
            ),
        }
    }

    fn logico(&mut self, hondo: usize) -> String {
        match self.azar.hasta(if hondo == 0 { 2 } else { 6 }) {
            0 => "cierto".into(),
            1 => "falso".into(),
            2 => format!("!({})", self.logico(hondo - 1)),
            3 => {
                let op = ["&&", "||"][self.azar.hasta(2)];
                format!(
                    "({} {op} {})",
                    self.logico(hondo - 1),
                    self.logico(hondo - 1)
                )
            }
            _ => {
                let op = ["==", "!=", "<", "<=", ">", ">="][self.azar.hasta(6)];
                format!(
                    "({} {op} {})",
                    self.entero(hondo - 1),
                    self.entero(hondo - 1)
                )
            }
        }
    }

    fn sentencias(&mut self, hondo: usize) {
        let antes = self.variables.len();
        for _ in 0..=self.azar.hasta(4) {
            match self.azar.hasta(if hondo == 0 { 4 } else { 7 }) {
                0 => {
                    let e = self.entero(3);
                    let _ = writeln!(self.texto, "escribe {e};");
                }
                1 => {
                    let e = self.entero(3);
                    self.hechas += 1;
                    let v = format!("v{}", self.hechas);
                    let _ = writeln!(self.texto, "sea {v} = {e};");
                    self.variables.push(v);
                }
                2 | 3 => {
                    let e = self.entero(3);
                    let cambiables: Vec<_> = self
                        .variables
                        .iter()
                        .filter(|v| v.starts_with('v'))
                        .collect();
                    if !cambiables.is_empty() {
                        let v = cambiables[self.azar.hasta(cambiables.len())];
                        let _ = writeln!(self.texto, "{v} = {e};");
                    }
                }
                4 => {
                    let c = self.logico(2);
                    let _ = writeln!(self.texto, "si {c} {{");
                    self.sentencias(hondo - 1);
                    if self.azar.hasta(2) == 0 {
                        self.texto.push_str("} sino {\n");
                        self.sentencias(hondo - 1);
                    }
                    if self.azar.hasta(6) == 0 {
                        self.texto.push_str("devuelve;\n");
                    }
                    self.texto.push_str("}\n");
                }
                _ => {
                    self.hechas += 1;
                    let i = format!("i{}", self.hechas);
                    let vueltas = self.azar.hasta(4);
                    let _ = writeln!(
                        self.texto,
                        "sea {i} = 0;\nmientras {i} < {vueltas} {{\n{i} = {i} + 1;"
                    );
                    self.variables.push(i);
                    self.sentencias(hondo - 1);
                    self.texto.push_str("}\n");
                }
            }
        }
        self.variables.truncate(antes);
    }
}

fn inventar(semilla: u64) -> String {
    let mut i = Inventor {
        azar: Azar(semilla.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1),
        texto: "fun ayuda(a, b) { si a < b { a - b } sino { b * 3 } }\nfun principal() -> Nada {\n"
            .into(),
        variables: Vec::new(),
        hechas: 0,
    };
    i.sentencias(3);
    i.sentencias(3);
    i.texto.push_str("}\n");
    i.texto
}

#[test]
fn todos_los_caminos_dan_lo_mismo() {
    let (mut escritos, mut antes, mut despues) = (0, 0, 0);
    for semilla in 1..=400 {
        let texto = inventar(semilla);
        let ri = analizar(&texto).unwrap_or_else(|e| panic!("{}\n{texto}", e[0].dibujar(&texto)));
        let mut optimizada = ri.clone();
        optimiza::optimizar(&mut optimizada);
        antes += ri.pasos();
        despues += optimizada.pasos();

        let maquina = |ri| {
            let mut salida = Vec::new();
            let r = ensamblar(ri).ejecutar(50_000_000, |n| salida.push(n));
            assert!(r.is_ok(), "semilla {semilla}: {r:?}\n{texto}");
            salida
        };
        let esperado = maquina(&ri);
        assert_eq!(
            esperado,
            maquina(&optimizada),
            "optimizador, semilla {semilla}\n{texto}"
        );
        for (como, ri) in [("tal cual", &ri), ("optimizada", &optimizada)] {
            let nativo = EnMemoria::nuevo(ri).expect("se traduce").recoger().1;
            assert_eq!(
                esperado, nativo,
                "nativo {como}, semilla {semilla}\n{texto}"
            );
        }
        escritos += esperado.len();
    }
    println!("{escritos} números iguales; pasos: {antes} → {despues}");
}

fn ejecutar(texto: &str) -> (Result<i64, Fallo>, Vec<i64>) {
    let mut ri = analizar(texto).unwrap_or_else(|e| panic!("{}", e[0].dibujar(texto)));
    optimiza::optimizar(&mut ri);
    let mut salida = Vec::new();
    let r = ensamblar(&ri).ejecutar(1_000_000, |n| salida.push(n));
    (r, salida)
}

#[test]
fn los_fallos_no_desaparecen_al_optimizar() {
    let (r, _) = ejecutar("fun principal() { sea x = 1 / 0; }");
    assert_eq!(r, Err(Fallo::DivisionPorCero));
    let (r, _) = ejecutar("fun f(n) -> Entero { f(n + 1) } fun principal() { f(0); }");
    assert_eq!(r, Err(Fallo::PilaAgotada));
    let (r, _) = ejecutar("fun principal() { mientras cierto { } }");
    assert_eq!(r, Err(Fallo::SinCombustible));
}

#[test]
fn intercambio_en_un_bucle() {
    let (_, salida) = ejecutar(
        "fun principal() { sea a = 1; sea b = 2; sea i = 0;
         mientras i < 3 { sea t = a; a = b; b = t; i = i + 1; } escribe a; escribe b; }",
    );
    assert_eq!(salida, [2, 1]);
}

#[test]
fn y_no_mira_lo_segundo_si_no_hace_falta() {
    let (r, salida) = ejecutar(
        "fun principal() { sea x = 0; si x != 0 && 10 / x > 1 { escribe 1; } sino { escribe 2; } }",
    );
    assert_eq!((r.is_ok(), salida), (true, vec![2]));
}
