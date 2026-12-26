//! `#[derive(Resumir)]` para la biblioteca `historial`.
//!
//! No se usa directamente: `historial` la vuelve a exportar junto al trait.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Error, Field, Fields, Ident, Result, Type, parse_macro_input};

/// Genera un struct con un `Rango` por campo e implementa `Resumir`.
///
/// Los campos marcados con `#[resumir(omitir)]` no participan.
#[proc_macro_derive(Resumir, attributes(resumir))]
pub fn derivar_resumir(entrada: TokenStream) -> TokenStream {
    let entrada = parse_macro_input!(entrada as DeriveInput);
    match campos_resumidos(&entrada) {
        Ok(campos) => generar(&entrada, &campos),
        Err(error) => error.into_compile_error().into(),
    }
}

/// Los campos que hay que resumir, o todos los errores encontrados.
fn campos_resumidos(entrada: &DeriveInput) -> Result<Vec<(&Ident, &Type)>> {
    let Data::Struct(datos) = &entrada.data else {
        return Err(Error::new_spanned(
            &entrada.ident,
            "Resumir solo se puede derivar en un struct",
        ));
    };
    let Fields::Named(campos) = &datos.fields else {
        return Err(Error::new_spanned(
            &entrada.ident,
            "Resumir necesita un struct con campos con nombre",
        ));
    };
    let mut elegidos = Vec::new();
    let mut errores: Option<Error> = None;
    for campo in &campos.named {
        match (se_omite(campo), &campo.ident) {
            (Ok(false), Some(nombre)) => elegidos.push((nombre, &campo.ty)),
            (Ok(_), _) => {}
            (Err(nuevo), _) => match &mut errores {
                Some(anteriores) => anteriores.combine(nuevo),
                None => errores = Some(nuevo),
            },
        }
    }
    if let Some(errores) = errores {
        return Err(errores);
    }
    if elegidos.is_empty() {
        return Err(Error::new_spanned(
            &entrada.ident,
            "no queda ningún campo que resumir",
        ));
    }
    Ok(elegidos)
}

fn se_omite(campo: &Field) -> Result<bool> {
    let mut omitir = false;
    for atributo in &campo.attrs {
        if atributo.path().is_ident("resumir") {
            atributo.parse_nested_meta(|opcion| {
                if opcion.path.is_ident("omitir") {
                    omitir = true;
                    Ok(())
                } else {
                    Err(opcion.error("opción desconocida, se esperaba `omitir`"))
                }
            })?;
        }
    }
    Ok(omitir)
}

fn generar(entrada: &DeriveInput, campos: &[(&Ident, &Type)]) -> TokenStream {
    let nombre = &entrada.ident;
    let visible = &entrada.vis;
    let resumen = format_ident!("{nombre}Resumen");
    let documento = format!("Resumen de varias muestras de [`{nombre}`].");
    let (genericos_impl, genericos_tipo, donde) = entrada.generics.split_for_impl();
    let campo: Vec<_> = campos.iter().map(|(campo, _)| campo).collect();
    let tipo = campos.iter().map(|(_, tipo)| tipo);

    quote! {
        #[doc = #documento]
        #[derive(Debug, Clone, Copy, PartialEq)]
        #visible struct #resumen {
            #(pub #campo: ::historial::Rango,)*
        }

        impl #genericos_impl ::historial::Resumir for #nombre #genericos_tipo #donde {
            type Resumen = #resumen;

            fn resumir<'muestra>(
                muestras: impl ::core::iter::Iterator<Item = &'muestra Self>,
            ) -> ::core::option::Option<Self::Resumen>
            where
                Self: 'muestra,
            {
                #(let mut #campo = ::historial::Acumulador::nuevo();)*
                for muestra in muestras {
                    #(#campo.anotar(<#tipo as ::historial::Magnitud>::en_f64(&muestra.#campo));)*
                }
                ::core::option::Option::Some(#resumen {
                    #(#campo: #campo.rango()?,)*
                })
            }
        }
    }
    .into()
}
