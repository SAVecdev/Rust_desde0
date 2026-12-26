//! De la representación intermedia a instrucciones del procesador, con Cranelift.
use crate::ri::{Destino, Fin, FuncionRi, Modulo, Paso, Valor};
use crate::sintaxis::Operador;
use cranelift_codegen::Context;
use cranelift_codegen::ir::{self, AbiParam, BlockArg, InstBuilder, condcodes::IntCC, types::I64};
use cranelift_codegen::settings::{self, Configurable};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{FuncId, Linkage, Module, default_libcall_names};
use cranelift_object::{ObjectBuilder, ObjectModule};
use std::cell::RefCell;
use std::collections::HashMap;
use std::error::Error;

type Res<T> = Result<T, Box<dyn Error>>;

/// Lo que el código generado necesita de fuera.
#[derive(Clone, Copy)]
struct Ayudantes {
    escribe: FuncId,
    entre: FuncId,
    resto: FuncId,
}

fn procesador(para_archivo: bool) -> Res<cranelift_codegen::isa::OwnedTargetIsa> {
    let mut f = settings::builder();
    f.set("opt_level", "speed")?;
    f.set("is_pic", if para_archivo { "true" } else { "false" })?;
    Ok(cranelift_native::builder()?.finish(settings::Flags::new(f))?)
}

fn firma<M: Module>(m: &M, entran: usize) -> ir::Signature {
    let mut s = m.make_signature();
    s.params = vec![AbiParam::new(I64); entran];
    s.returns = vec![AbiParam::new(I64)];
    s
}

/// Traduce todo el programa. Vale igual para memoria que para un archivo.
fn generar<M: Module>(m: &mut M, ri: &Modulo) -> Res<FuncId> {
    let mut externa = |nombre, n| -> Res<FuncId> {
        let firma = firma(m, n);
        Ok(m.declare_function(nombre, Linkage::Import, &firma)?)
    };
    let ayudantes = Ayudantes {
        escribe: externa("nuez_escribe", 1)?,
        entre: externa("nuez_entre", 2)?,
        resto: externa("nuez_resto", 2)?,
    };
    // Primero se declaran todas, porque unas llaman a otras.
    let mut ids = Vec::new();
    for f in &ri.funciones {
        let firma = firma(m, f.trozos[0].parametros.len());
        let visible = if f.nombre == "principal" {
            Linkage::Export
        } else {
            Linkage::Local
        };
        ids.push(m.declare_function(&format!("nuez_fun_{}", f.nombre), visible, &firma)?);
    }
    let mut contexto = m.make_context();
    let mut constructor = FunctionBuilderContext::new();
    for (f, id) in ri.funciones.iter().zip(&ids) {
        contexto.func.signature = firma(m, f.trozos[0].parametros.len());
        funcion(m, &mut contexto, &mut constructor, f, &ids, ayudantes);
        m.define_function(*id, &mut contexto)?;
        m.clear_context(&mut contexto);
    }
    Ok(ids[ri.principal()])
}

fn funcion<M: Module>(
    m: &mut M,
    contexto: &mut Context,
    constructor: &mut FunctionBuilderContext,
    f: &FuncionRi,
    ids: &[FuncId],
    ayudantes: Ayudantes,
) {
    let mut c = FunctionBuilder::new(&mut contexto.func, constructor);
    let trozos: Vec<ir::Block> = f.trozos.iter().map(|_| c.create_block()).collect();
    // Nuestros valores y los de Cranelift se corresponden uno a uno.
    let mut valores: HashMap<Valor, ir::Value> = HashMap::new();
    for (t, b) in f.trozos.iter().zip(&trozos) {
        for p in &t.parametros {
            valores.insert(*p, c.append_block_param(*b, I64));
        }
    }
    let constantes: HashMap<Valor, i64> = (f.trozos.iter().flat_map(|t| &t.pasos))
        .filter_map(|(v, p)| match p {
            Paso::Constante(n) => Some((*v, *n)),
            _ => None,
        })
        .collect();

    // Un valor puede usarse en un trozo escrito antes que el que lo define,
    // así que se recorren en un orden en el que todo llega definido.
    for i in orden(f) {
        let t = &f.trozos[i];
        c.switch_to_block(trozos[i]);
        for (v, p) in &t.pasos {
            let mut llamar = |c: &mut FunctionBuilder, id: FuncId, args: &[ir::Value]| {
                let otra = m.declare_func_in_func(id, c.func);
                let llamada = c.ins().call(otra, args);
                c.inst_results(llamada)[0]
            };
            let nuevo = match p {
                Paso::Constante(n) => c.ins().iconst(I64, *n),
                Paso::Escribe(a) => llamar(&mut c, ayudantes.escribe, &[valores[a]]),
                Paso::Llama(n, args) => {
                    let args: Vec<_> = args.iter().map(|a| valores[a]).collect();
                    llamar(&mut c, ids[*n], &args)
                }
                Paso::Opera(op, a, b) => {
                    let (x, y) = (valores[a], valores[b]);
                    use Operador::*;
                    match op {
                        Suma => c.ins().iadd(x, y),
                        Resta => c.ins().isub(x, y),
                        Por => c.ins().imul(x, y),
                        // El procesador falla al dividir entre 0, y también con el
                        // número más pequeño entre -1. Solo es directo si no puede pasar.
                        Entre | Resto => {
                            let directo = constantes.get(b).is_some_and(|n| !matches!(n, 0 | -1));
                            match (op, directo) {
                                (Entre, true) => c.ins().sdiv(x, y),
                                (_, true) => c.ins().srem(x, y),
                                (Entre, false) => llamar(&mut c, ayudantes.entre, &[x, y]),
                                (_, false) => llamar(&mut c, ayudantes.resto, &[x, y]),
                            }
                        }
                        Y => c.ins().band(x, y),
                        O => c.ins().bor(x, y),
                        comparar => {
                            let como = match comparar {
                                Igual => IntCC::Equal,
                                Distinto => IntCC::NotEqual,
                                Menor => IntCC::SignedLessThan,
                                MenorIgual => IntCC::SignedLessThanOrEqual,
                                Mayor => IntCC::SignedGreaterThan,
                                _ => IntCC::SignedGreaterThanOrEqual,
                            };
                            let bit = c.ins().icmp(como, x, y);
                            c.ins().uextend(I64, bit)
                        }
                    }
                }
            };
            valores.insert(*v, nuevo);
        }
        let args = |d: &Destino| -> Vec<BlockArg> {
            d.args.iter().map(|a| BlockArg::Value(valores[a])).collect()
        };
        match &t.fin {
            Fin::Ir(d) => {
                c.ins().jump(trozos[d.trozo], &args(d));
            }
            Fin::Si(v, a, b) => {
                let (aa, ab) = (args(a), args(b));
                c.ins()
                    .brif(valores[v], trozos[a.trozo], &aa, trozos[b.trozo], &ab);
            }
            Fin::Devuelve(v) => {
                c.ins().return_(&[valores[v]]);
            }
        }
    }
    c.seal_all_blocks();
    c.finalize(m.target_config());
}

/// Un orden en el que cada trozo va después de los que lo dominan.
fn orden(f: &FuncionRi) -> Vec<usize> {
    let mut vistos = vec![false; f.trozos.len()];
    let mut salida = Vec::new();
    // (trozo, cuántos de sus destinos se han mirado)
    let mut pila = vec![(0, 0)];
    vistos[0] = true;
    while let Some((i, n)) = pila.last_mut() {
        let siguiente = f.trozos[*i].fin.destinos().nth(*n).map(|d| d.trozo);
        *n += 1;
        match siguiente {
            Some(j) if !vistos[j] => {
                vistos[j] = true;
                pila.push((j, 0));
            }
            Some(_) => {}
            None => {
                salida.push(*i);
                pila.pop();
            }
        }
    }
    salida.reverse();
    salida
}

// ---------- Ejecutar en memoria ----------

thread_local! {
    /// Si hay una lista, `escribe` guarda en ella en lugar de mostrar.
    static RECOGIDO: RefCell<Option<Vec<i64>>> = const { RefCell::new(None) };
}

extern "C" fn escribe(n: i64) -> i64 {
    RECOGIDO.with_borrow_mut(|r| match r {
        Some(lista) => lista.push(n),
        None => println!("{n}"),
    });
    0
}

fn sin_cero(b: i64) -> i64 {
    if b == 0 {
        // Debajo de nosotros hay código que no sabe nada de pánicos de Rust:
        // no se puede volver, así que se termina aquí.
        eprintln!("fallo: división por cero");
        std::process::exit(3);
    }
    b
}
extern "C" fn entre(a: i64, b: i64) -> i64 {
    a.wrapping_div(sin_cero(b))
}
extern "C" fn resto(a: i64, b: i64) -> i64 {
    a.wrapping_rem(sin_cero(b))
}

/// Un programa traducido y listo en la memoria.
pub struct EnMemoria {
    modulo: Option<JITModule>,
    entrada: extern "C" fn() -> i64,
}

impl EnMemoria {
    pub fn nuevo(ri: &Modulo) -> Res<Self> {
        let mut c = JITBuilder::with_isa(procesador(false)?, default_libcall_names());
        c.symbol("nuez_escribe", escribe as *const u8);
        c.symbol("nuez_entre", entre as *const u8);
        c.symbol("nuez_resto", resto as *const u8);
        let mut m = JITModule::new(c);
        let principal = generar(&mut m, ri)?;
        m.finalize_definitions()?; // la memoria deja de poder escribirse y pasa a ejecutarse
        let p = m.get_finalized_function(principal);
        // SAFETY: `p` es el código de «principal», generado con esta misma firma:
        // sin parámetros y con un i64 de vuelta, según el convenio de C de la máquina.
        let entrada = unsafe { std::mem::transmute::<*const u8, extern "C" fn() -> i64>(p) };
        Ok(Self {
            modulo: Some(m),
            entrada,
        })
    }

    pub fn ejecutar(&self) -> i64 {
        (self.entrada)()
    }

    /// Ejecuta y devuelve lo que ha escrito, en lugar de mostrarlo.
    pub fn recoger(&self) -> (i64, Vec<i64>) {
        RECOGIDO.set(Some(Vec::new()));
        let v = self.ejecutar();
        (v, RECOGIDO.take().unwrap_or_default())
    }
}

impl Drop for EnMemoria {
    fn drop(&mut self) {
        if let Some(m) = self.modulo.take() {
            // SAFETY: `entrada` es privada y solo se usa con `&self`: nadie puede
            // estar ejecutando este código ni volver a llamarlo.
            unsafe { m.free_memory() };
        }
    }
}

// ---------- Guardar en un archivo ----------

/// Los bytes de un archivo objeto, listo para enlazar.
pub fn objeto(ri: &Modulo) -> Res<Vec<u8>> {
    let c = ObjectBuilder::new(procesador(true)?, "nuez", default_libcall_names())?;
    let mut m = ObjectModule::new(c);
    generar(&mut m, ri)?;
    Ok(m.finish().emit()?)
}
