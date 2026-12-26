use std::num::ParseIntError;
use std::sync::Mutex;
use std::sync::mpsc::sync_channel;
use std::thread;

#[derive(Debug, Default, PartialEq)]
pub struct Informe {
    pub cuadrados: Vec<u64>,
    pub errores: Vec<(usize, String)>,
}

fn cuadrado(linea: &str) -> Result<u64, ParseIntError> {
    linea.trim().parse::<u32>().map(|n| u64::from(n).pow(2))
}

pub fn procesar(lineas: &[String], trabajadores: usize) -> Informe {
    let (entrada, pendientes) = sync_channel::<(usize, &String)>(4);
    let (hechos, salida) = sync_channel(4);
    let pendientes = Mutex::new(pendientes);
    let mut todo: Vec<(usize, Result<u64, ParseIntError>)> = thread::scope(|s| {
        s.spawn(move || {
            for par in lineas.iter().enumerate() {
                if entrada.send(par).is_err() {
                    break;
                }
            }
        });
        for _ in 0..trabajadores.max(1) {
            let hechos = hechos.clone();
            let pendientes = &pendientes;
            s.spawn(move || {
                loop {
                    let siguiente = pendientes.lock().unwrap().recv();
                    let Ok((numero, linea)) = siguiente else {
                        break;
                    };
                    if hechos.send((numero, cuadrado(linea))).is_err() {
                        break;
                    }
                }
            });
        }
        drop(hechos);
        salida.iter().collect()
    });
    todo.sort_by_key(|(numero, _)| *numero);

    let mut informe = Informe::default();
    for (numero, resultado) in todo {
        match resultado {
            Ok(n) => informe.cuadrados.push(n),
            Err(e) => informe.errores.push((numero + 1, e.to_string())),
        }
    }
    informe
}

fn main() {
    let lineas: Vec<String> = ["3", "hola", "5", "", "7"].map(String::from).to_vec();
    println!("{:#?}", procesar(&lineas, 3));
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn da_lo_mismo_que_en_orden() {
        for cuantas in [0, 1, 5, 500] {
            let lineas: Vec<String> = (0..cuantas)
                .map(|i| {
                    if i % 7 == 3 {
                        "x".into()
                    } else {
                        i.to_string()
                    }
                })
                .collect();
            let esperado: Vec<u64> = lineas.iter().filter_map(|l| cuadrado(l).ok()).collect();
            for trabajadores in [1, 2, 8] {
                let informe = procesar(&lineas, trabajadores);
                assert_eq!(informe.cuadrados, esperado);
                assert_eq!(informe.errores.len(), lineas.len() - esperado.len());
            }
        }
    }
}
