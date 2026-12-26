use std::marker::PhantomData;

struct Borrador;
struct Pagado;
struct Enviado;

struct Pedido<Estado> {
    articulos: Vec<String>,
    _estado: PhantomData<Estado>,
}

impl<E> Pedido<E> {
    fn pasar_a<Otro>(self) -> Pedido<Otro> {
        Pedido {
            articulos: self.articulos,
            _estado: PhantomData,
        }
    }

    fn cuantos(&self) -> usize {
        self.articulos.len()
    }
}

impl Pedido<Borrador> {
    fn nuevo() -> Self {
        Pedido {
            articulos: Vec::new(),
            _estado: PhantomData,
        }
    }

    fn con(mut self, articulo: &str) -> Self {
        self.articulos.push(articulo.to_string());
        self
    }

    fn pagar(self) -> Pedido<Pagado> {
        self.pasar_a()
    }
}

impl Pedido<Pagado> {
    fn enviar(self) -> Pedido<Enviado> {
        self.pasar_a()
    }
}

impl Pedido<Enviado> {
    fn seguimiento(&self) -> String {
        format!("ES-{:04}", self.cuantos() * 17)
    }
}

fn main() {
    let pedido = Pedido::nuevo().con("teclado").con("ratón");
    println!("{} artículos", pedido.cuantos());
    let enviado = pedido.pagar().enviar();
    println!("{}", enviado.seguimiento());
    println!(
        "{} y {} bytes",
        size_of::<Pedido<Pagado>>(),
        size_of::<Vec<String>>()
    );
}
