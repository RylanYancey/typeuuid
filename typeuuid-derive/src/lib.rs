
use proc_macro::TokenStream;
use proc_macro2::{Literal, TokenStream as TokenStream2};
use syn::{parse_macro_input, Attribute, DeriveInput, Error, Expr, ExprLit, Lit, Meta, Result, WhereClause};
use quote::quote;

#[proc_macro_derive(TypeUuid, attributes(uuid))]
pub fn type_uuid_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    match impl_type_uuid(&input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

fn impl_type_uuid(input: &DeriveInput) -> Result<TokenStream2> {
    let name = &input.ident;
    let uuid = extract_uuid_from_attrs(&input.attrs)?;
    let generics = &input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let type_params: Vec<_> = generics.type_params().collect(); 

    let (where_clause_ext, uuid_expr) = if type_params.is_empty() {
        (where_clause.cloned(), quote! { #uuid })
    } else {
        // get or initialize where clause
        let mut where_clause = where_clause.cloned().unwrap_or_else(|| syn::parse_quote! { where });

        // push the TypeUuid bound
        for param in &type_params {
            let param_ident = &param.ident;
            where_clause.predicates.push(
                syn::parse_quote! {
                    #param_ident: TypeUuid
                }
            );
        }

        // create the uuid slice mix expression
        let generic_uuids = type_params.iter().map(|param| {
            let param_ident = &param.ident;
            quote! { #param_ident::type_uuid() }
        });
        let uuid_expr = quote! { typeuuid::__mix_generics(&[#uuid, #(#generic_uuids),*]) };

        (Some(where_clause), uuid_expr)
    };

    let out = quote! {
        impl #impl_generics TypeUuid for #name #ty_generics #where_clause_ext {
            fn type_uuid() -> u128 {
                #uuid_expr
            }
        }
    };

    Ok(out)
}

fn extract_uuid_from_attrs(attrs: &[syn::Attribute]) -> Result<TokenStream2> {
    for attr in attrs {
        if attr.path().is_ident("uuid") {
            match &attr.meta {
                Meta::NameValue(meta) => {
                    match &meta.value {
                        Expr::Lit(ExprLit { lit: Lit::Int(lit_int), .. }) => {
                            let value: u128 = lit_int.base10_parse()?;
                            return Ok(quote! { #value })
                        },
                        _ => return Err(Error::new_spanned(
                            attr,
                            "uuid must be a 128-bit integer literal. (e.g. '#[uuid=0x21053c863006c4dd9d71de89722549a7]')"
                        ))
                    }
                },
                _ => return Err(Error::new_spanned(
                    attr,
                    "uuid must be be in the form '#[uuid = 0x...]')"
                ))
            }
        }
    }

    Err(Error::new_spanned(
        attrs.first(),
        "TypeUuid derive requires a #[uuid = 0x...] attribute"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    #[test]
    fn test_simple() {
        let input: DeriveInput = parse_quote! {
            #[uuid = 0x21053c863006c4dd9d71de89722549a7]
            struct MyType;
        };
        
        let result = impl_type_uuid(&input).unwrap();
        let expected = quote! {
            impl TypeUuid for MyType {
                fn type_uuid() -> u128 {
                    43891712921208357653863387273204418983u128
                }
            }
        };
        
        assert_eq!(result.to_string(), expected.to_string());
    }

    #[test]
    fn test_single_generic() {
        let input: DeriveInput = parse_quote! {
            #[uuid = 0x21053c863006c4dd9d71de89722549a7]
            struct MyType<T>(pub T);
        };
        
        let result = impl_type_uuid(&input).unwrap();
        let expected = quote! {
            impl<T> TypeUuid for MyType<T> 
            where
                T: TypeUuid
            {
                fn type_uuid() -> u128 {
                    typeuuid::__mix_generics(&[43891712921208357653863387273204418983u128, T::type_uuid()])
                }
            }
        };
        
        assert_eq!(result.to_string(), expected.to_string());
    }

    #[test]
    fn test_multi_generic() {
        let input: DeriveInput = parse_quote! {
            #[uuid = 0x21053c863006c4dd9d71de89722549a7]
            struct MyType<A, B>(pub A, pub B);
        };
        
        let result = impl_type_uuid(&input).unwrap();
        let expected = quote! {
            impl<A, B> TypeUuid for MyType<A, B> 
            where
                A: TypeUuid,
                B: TypeUuid
            {
                fn type_uuid() -> u128 {
                    typeuuid::__mix_generics(&[43891712921208357653863387273204418983u128, A::type_uuid(), B::type_uuid()])
                }
            }
        };
        
        assert_eq!(result.to_string(), expected.to_string());
    }
}