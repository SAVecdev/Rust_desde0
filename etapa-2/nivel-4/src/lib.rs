//! Reglas de un inventario de tienda. Nada de aquí lee del teclado ni imprime.

/// Todo lo que puede salir mal al usar el inventario.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorInventario {
    CantidadCero,
    YaExiste(String),
    NoExiste(String),
    SinUnidades { nombre: String, quedan: u32 },
    Demasiadas,
}

impl ErrorInventario {
    pub fn mensaje(&self) -> String {
        match self {
            Self::CantidadCero => String::from("La cantidad debe ser al menos 1"),
            Self::YaExiste(nombre) => format!("Ya hay un producto llamado {nombre}"),
            Self::NoExiste(nombre) => format!("No vendemos {nombre}. Prueba con «alta»"),
            Self::SinUnidades { nombre, quedan } => format!("De {nombre} solo quedan {quedan}"),
            Self::Demasiadas => String::from("Son más unidades de las que se pueden contar"),
        }
    }
}

/// Un número de unidades que nunca es cero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cantidad(u32);

impl Cantidad {
    pub fn nueva(n: u32) -> Result<Self, ErrorInventario> {
        if n == 0 {
            return Err(ErrorInventario::CantidadCero);
        }
        Ok(Self(n))
    }

    pub fn valor(self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Producto {
    nombre: String,
    precio: u32,
    unidades: u32,
}

impl Producto {
    pub fn nombre(&self) -> &str {
        &self.nombre
    }

    pub fn precio(&self) -> u32 {
        self.precio
    }

    pub fn unidades(&self) -> u32 {
        self.unidades
    }
}

/// La colección de productos. No admite dos con el mismo nombre.
#[derive(Debug, Default)]
pub struct Inventario {
    productos: Vec<Producto>,
}

impl Inventario {
    pub fn nuevo() -> Self {
        Self::default()
    }

    pub fn productos(&self) -> &[Producto] {
        &self.productos
    }

    pub fn buscar(&self, nombre: &str) -> Option<&Producto> {
        self.productos.iter().find(|p| p.nombre == nombre)
    }

    fn buscar_mut(&mut self, nombre: &str) -> Result<&mut Producto, ErrorInventario> {
        self.productos
            .iter_mut()
            .find(|p| p.nombre == nombre)
            .ok_or_else(|| ErrorInventario::NoExiste(nombre.to_string()))
    }

    pub fn alta(&mut self, nombre: &str, precio: u32) -> Result<(), ErrorInventario> {
        if self.buscar(nombre).is_some() {
            return Err(ErrorInventario::YaExiste(nombre.to_string()));
        }
        self.productos.push(Producto {
            nombre: nombre.to_string(),
            precio,
            unidades: 0,
        });
        Ok(())
    }

    pub fn entrada(&mut self, nombre: &str, n: Cantidad) -> Result<u32, ErrorInventario> {
        let producto = self.buscar_mut(nombre)?;
        let nuevas = producto
            .unidades
            .checked_add(n.valor())
            .ok_or(ErrorInventario::Demasiadas)?;
        producto.unidades = nuevas;
        Ok(nuevas)
    }

    pub fn salida(&mut self, nombre: &str, n: Cantidad) -> Result<u32, ErrorInventario> {
        let producto = self.buscar_mut(nombre)?;
        let Some(quedan) = producto.unidades.checked_sub(n.valor()) else {
            return Err(ErrorInventario::SinUnidades {
                nombre: nombre.to_string(),
                quedan: producto.unidades,
            });
        };
        producto.unidades = quedan;
        Ok(quedan)
    }

    /// Valor de todas las existencias, en céntimos.
    pub fn valor_total(&self) -> u64 {
        let mut total = 0;
        for p in &self.productos {
            total += u64::from(p.precio) * u64::from(p.unidades);
        }
        total
    }
}

/// Lo que una persona puede pedir en la terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Orden {
    Alta { nombre: String, precio: u32 },
    Entrada { nombre: String, cantidad: Cantidad },
    Salida { nombre: String, cantidad: Cantidad },
    Listar,
    Ayuda,
    Salir,
}

/// Por qué una línea no se pudo convertir en una orden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorOrden {
    Vacia,
    Desconocida(String),
    Uso(&'static str),
    NoEsNumero(String),
    Cantidad(ErrorInventario),
}

impl ErrorOrden {
    pub fn mensaje(&self) -> String {
        match self {
            Self::Vacia => String::from("Escribe una orden, o «ayuda»"),
            Self::Desconocida(palabra) => format!("No conozco «{palabra}». Prueba «ayuda»"),
            Self::Uso(ejemplo) => format!("Se escribe así: {ejemplo}"),
            Self::NoEsNumero(texto) => format!("«{texto}» no es un número entero"),
            Self::Cantidad(e) => e.mensaje(),
        }
    }
}

fn numero(texto: &str) -> Result<u32, ErrorOrden> {
    texto
        .parse()
        .map_err(|_| ErrorOrden::NoEsNumero(texto.to_string()))
}

fn cantidad(texto: &str) -> Result<Cantidad, ErrorOrden> {
    Cantidad::nueva(numero(texto)?).map_err(ErrorOrden::Cantidad)
}

impl Orden {
    /// Interpreta una línea escrita por una persona.
    pub fn leer(linea: &str) -> Result<Self, ErrorOrden> {
        let minusculas = linea.to_lowercase();
        let partes: Vec<&str> = minusculas.split_whitespace().collect();
        match partes.as_slice() {
            [] => Err(ErrorOrden::Vacia),
            ["alta", nombre, precio] => Ok(Self::Alta {
                nombre: nombre.to_string(),
                precio: numero(precio)?,
            }),
            ["entrada", nombre, n] => Ok(Self::Entrada {
                nombre: nombre.to_string(),
                cantidad: cantidad(n)?,
            }),
            ["salida", nombre, n] => Ok(Self::Salida {
                nombre: nombre.to_string(),
                cantidad: cantidad(n)?,
            }),
            ["listar"] => Ok(Self::Listar),
            ["ayuda"] => Ok(Self::Ayuda),
            ["salir"] => Ok(Self::Salir),
            ["alta", ..] => Err(ErrorOrden::Uso("alta clavo 5")),
            ["entrada", ..] => Err(ErrorOrden::Uso("entrada clavo 100")),
            ["salida", ..] => Err(ErrorOrden::Uso("salida clavo 30")),
            [otra, ..] => Err(ErrorOrden::Desconocida(otra.to_string())),
        }
    }
}
