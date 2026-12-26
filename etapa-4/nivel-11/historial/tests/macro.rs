//! Lo que la macro debe rechazar, y con qué palabras.

#[test]
fn los_errores_se_entienden() {
    trybuild::TestCases::new().compile_fail("tests/ui/*.rs");
}
