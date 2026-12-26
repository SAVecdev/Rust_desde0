use mio::net::{TcpListener, TcpStream};
use mio::{Events, Interest, Poll, Token};
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, ErrorKind, Read, Write};
use std::{net, thread};

const OYENTE: Token = Token(0);

struct Conexion {
    canal: TcpStream,
    leido: Vec<u8>,
    por_escribir: Vec<u8>,
}

impl Conexion {
    /// Lee todo lo que haya. `false` si el otro lado ha terminado.
    fn leer(&mut self) -> io::Result<bool> {
        let mut bufer = [0; 1024];
        loop {
            match self.canal.read(&mut bufer) {
                Ok(0) => return Ok(false),
                Ok(n) => self.leido.extend(&bufer[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(true),
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
    }

    /// Prepara la respuesta de cada línea completa.
    fn procesar(&mut self) {
        while let Some(fin) = self.leido.iter().position(|b| *b == b'\n') {
            let linea: Vec<u8> = self.leido.drain(..=fin).collect();
            self.por_escribir.extend(linea.to_ascii_uppercase());
        }
    }

    /// Escribe lo que quepa. Lo demás espera al próximo aviso.
    fn escribir(&mut self) -> io::Result<()> {
        while !self.por_escribir.is_empty() {
            match self.canal.write(&self.por_escribir) {
                Ok(0) => return Err(ErrorKind::WriteZero.into()),
                Ok(n) => drop(self.por_escribir.drain(..n)),
                Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(()),
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    /// `false` cuando hay que cerrarla.
    fn atender(&mut self) -> io::Result<bool> {
        let sigue = self.leer()?;
        self.procesar();
        self.escribir()?;
        Ok(sigue)
    }
}

/// Atiende hasta que se hayan ido `despedidas` clientes.
fn servir(mut oyente: TcpListener, despedidas: usize) -> io::Result<()> {
    let mut sondeo = Poll::new()?;
    let mut avisos = Events::with_capacity(128);
    sondeo
        .registry()
        .register(&mut oyente, OYENTE, Interest::READABLE)?;
    let mut conexiones = HashMap::new();
    let mut siguiente = 1;
    let mut idas = 0;
    while idas < despedidas {
        sondeo.poll(&mut avisos, None)?; // aquí duerme, y solo aquí
        for aviso in &avisos {
            if aviso.token() == OYENTE {
                loop {
                    let mut canal = match oyente.accept() {
                        Ok((canal, _)) => canal,
                        Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                        Err(e) => return Err(e),
                    };
                    let ficha = Token(siguiente);
                    siguiente += 1;
                    let interes = Interest::READABLE | Interest::WRITABLE;
                    sondeo.registry().register(&mut canal, ficha, interes)?;
                    let nueva = Conexion {
                        canal,
                        leido: vec![],
                        por_escribir: vec![],
                    };
                    conexiones.insert(ficha, nueva);
                }
            } else if let Some(conexion) = conexiones.get_mut(&aviso.token()) {
                // Un error de un cliente no debe tirar a los demás.
                if !conexion.atender().unwrap_or(false) {
                    conexiones.remove(&aviso.token());
                    idas += 1;
                }
            }
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let oyente = TcpListener::bind("127.0.0.1:0".parse().expect("es una dirección"))?;
    let direccion = oyente.local_addr()?;
    const CLIENTES: usize = 200;
    let servidor = thread::spawn(move || servir(oyente, CLIENTES));

    // Doscientas conexiones abiertas a la vez, y hablan en orden inverso.
    let mut clientes = Vec::new();
    for _ in 0..CLIENTES {
        clientes.push(BufReader::new(net::TcpStream::connect(direccion)?));
    }
    let mut bien = 0;
    for (i, cliente) in clientes.iter_mut().enumerate().rev() {
        writeln!(cliente.get_mut(), "soy el {i}")?;
        let mut respuesta = String::new();
        cliente.read_line(&mut respuesta)?;
        bien += usize::from(respuesta == format!("SOY EL {i}\n"));
    }
    drop(clientes);
    servidor.join().expect("el servidor no entra en pánico")?;
    println!("{bien} respuestas correctas con un hilo");
    Ok(())
}
