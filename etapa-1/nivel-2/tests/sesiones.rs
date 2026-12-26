use std::io::Write;
use std::process::{Command, Stdio};

fn sesion(bin: &str, args: &[&str], entrada: &str) -> String {
    let mut proceso = Command::new(bin)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    proceso
        .stdin
        .take()
        .unwrap()
        .write_all(entrada.as_bytes())
        .unwrap();
    let salida = proceso.wait_with_output().unwrap();
    assert!(salida.status.success());
    String::from_utf8(salida.stdout).unwrap()
}

#[test]
fn calculadora_reintenta_y_divide() {
    let texto = sesion(env!("CARGO_BIN_EXE_calculadora"), &[], "NaN\n7\n/\n2\n");
    assert!(texto.contains("finito"));
    assert!(texto.contains("Resultado: 3.5"));
}

#[test]
fn conversor_admite_minusculas() {
    let texto = sesion(env!("CARGO_BIN_EXE_conversor"), &[], "f\n68\n");
    assert!(texto.contains("20.00 °C"));
}

#[test]
fn ultimo_intento() {
    let texto = sesion(
        env!("CARGO_BIN_EXE_adivina"),
        &["100"],
        "x\n1\n2\n3\n4\n5\n6\n100\n",
    );
    assert!(texto.contains("Acertaste en 7"));
    assert!(!texto.contains("Fin de la partida"));
}

#[test]
fn pierde_en_siete() {
    let texto = sesion(
        env!("CARGO_BIN_EXE_adivina"),
        &["100"],
        "1\n2\n3\n4\n5\n6\n7\n",
    );
    assert!(texto.contains("Era 100"));
    assert!(!texto.contains("Acertaste"));
}

#[test]
fn saldo_tras_rechazos() {
    let texto = sesion(
        env!("CARGO_BIN_EXE_cajero"),
        &[],
        "R\n1001\nI\n50\nR\n1050\nS\n",
    );
    let saldos: Vec<_> = texto
        .lines()
        .filter(|s| s.starts_with("Saldo ") && !s.contains("insuficiente"))
        .collect();
    assert_eq!(
        saldos,
        ["Saldo 10.00", "Saldo 10.00", "Saldo 10.50", "Saldo 0.00"]
    );
}
