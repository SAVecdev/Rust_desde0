/// Separa `clave = valor` y pasa cada pareja a `usar`, sin copiar.
fn cada_pareja<F>(texto: &str, mut usar: F)
where
    F: for<'t> FnMut(&'t str, &'t str) -> bool,
{
    for linea in texto.lines() {
        let limpia = linea.replace('\t', " "); // vive solo en esta vuelta
        if let Some((clave, valor)) = limpia.split_once('=')
            && !usar(clave.trim(), valor.trim())
        {
            return;
        }
    }
}

fn main() {
    let texto = "nombre = Ana\n# nota\npuerto\t=\t8080\nmodo = lento";
    let mut puerto = None;
    cada_pareja(texto, |clave, valor| {
        println!("{clave} → {valor}");
        if clave == "puerto" {
            puerto = valor.parse::<u16>().ok();
        }
        puerto.is_none() // seguir mientras no lo encontremos
    });
    println!("{puerto:?}");
}
