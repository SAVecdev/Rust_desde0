use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Numero(f64),
    Suma(Box<Expr>, Box<Expr>),
    Producto(Box<Expr>, Box<Expr>),
}

impl Expr {
    fn suma(a: Expr, b: Expr) -> Expr {
        Expr::Suma(Box::new(a), Box::new(b))
    }

    fn producto(a: Expr, b: Expr) -> Expr {
        Expr::Producto(Box::new(a), Box::new(b))
    }

    fn valor(&self) -> f64 {
        match self {
            Expr::Numero(n) => *n,
            Expr::Suma(a, b) => a.valor() + b.valor(),
            Expr::Producto(a, b) => a.valor() * b.valor(),
        }
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Expr::Numero(n) => write!(f, "{n}"),
            Expr::Suma(a, b) => write!(f, "({a} + {b})"),
            Expr::Producto(a, b) => write!(f, "{a} * {b}"),
        }
    }
}

fn main() {
    let cuenta = Expr::producto(
        Expr::suma(Expr::Numero(2.0), Expr::Numero(3.0)),
        Expr::Numero(4.0),
    );
    println!("{cuenta} = {}", cuenta.valor());
}
