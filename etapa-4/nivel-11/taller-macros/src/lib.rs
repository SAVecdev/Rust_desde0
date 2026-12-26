//! Macros procedimentales del capítulo 7.

use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Error, Fields, parse_macro_input};

/// Añade a un struct la constante `CAMPOS`, con los nombres de sus campos.
#[proc_macro_derive(Campos)]
pub fn derivar_campos(entrada: TokenStream) -> TokenStream {
    let entrada = parse_macro_input!(entrada as DeriveInput);
    let nombre = &entrada.ident;

    let Data::Struct(datos) = &entrada.data else {
        return fallo(nombre, "Campos solo funciona con structs");
    };
    let Fields::Named(campos) = &datos.fields else {
        return fallo(nombre, "Campos necesita campos con nombre");
    };
    let nombres = campos
        .named
        .iter()
        .filter_map(|c| c.ident.as_ref())
        .map(ToString::to_string);
    let (genericos_impl, genericos_tipo, donde) = entrada.generics.split_for_impl();

    quote! {
        impl #genericos_impl #nombre #genericos_tipo #donde {
            /// Los nombres de los campos, en el orden en que se escribieron.
            pub const CAMPOS: &'static [&'static str] = &[#(#nombres),*];
        }
    }
    .into()
}

/// Un error del compilador que señala `sitio`.
fn fallo(sitio: &syn::Ident, mensaje: &str) -> TokenStream {
    Error::new_spanned(sitio, mensaje)
        .into_compile_error()
        .into()
}
