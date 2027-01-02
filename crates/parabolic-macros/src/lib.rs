use proc_macro::TokenStream;
use quote::quote;
use std::collections::HashSet;
use syn::{Data, DeriveInput, Error, Expr, Ident, LitInt, LitStr, parse_macro_input};

#[proc_macro_derive(Configure, attributes(configure))]
pub fn derive_configure(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let mut key = None;
    for attribute in input
        .attrs
        .iter()
        .filter(|a| a.path().is_ident("configure"))
    {
        if let Err(error) = attribute.parse_nested_meta(|meta| {
            if !meta.path.is_ident("key") {
                return Err(meta.error("expected `key`"));
            }
            key = Some(meta.value()?.parse::<LitStr>()?);
            Ok(())
        }) {
            return error.into_compile_error().into();
        }
    }
    let name = &input.ident;
    let Some(key) = key else {
        return Error::new_spanned(name, "add `#[configure(key = \"...\")]` to the struct")
            .into_compile_error()
            .into();
    };
    quote! {
        const _: () = {
            use crate::config::Configure;
            impl Configure for #name {
                const KEY: &str = #key;
            }
        };
    }
    .into()
}

#[proc_macro_derive(HumanError, attributes(human))]
pub fn derive_human_error(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let Data::Enum(ref data) = input.data else {
        return Error::new_spanned(&input.ident, "HumanError can only be derived for enums")
            .into_compile_error()
            .into();
    };
    let mut prefix = None;
    for attribute in input.attrs.iter().filter(|a| a.path().is_ident("human")) {
        if let Err(error) = attribute.parse_nested_meta(|meta| {
            if !meta.path.is_ident("prefix") {
                return Err(meta.error("expected `prefix`"));
            }
            prefix = Some(meta.value()?.parse::<LitStr>()?.value());
            Ok(())
        }) {
            return error.into_compile_error().into();
        }
    }
    let mut numbers = HashSet::new();
    let mut codes = Vec::new();
    let mut descriptions = Vec::new();
    let mut reportables = Vec::new();
    let mut has_description = false;
    for variant in &data.variants {
        let name = &variant.ident;
        let mut number = None;
        let mut description = None;
        let mut expected = false;
        for attribute in variant.attrs.iter().filter(|a| a.path().is_ident("human")) {
            if let Err(error) = attribute.parse_nested_meta(|meta| {
                if meta.path.is_ident("code") {
                    number = Some(meta.value()?.parse::<LitInt>()?.base10_parse::<u16>()?);
                } else if meta.path.is_ident("description") {
                    description = Some(meta.value()?.parse::<Expr>()?);
                } else if meta.path.is_ident("expected") {
                    expected = true;
                } else {
                    return Err(meta.error("unknown `human` key"));
                }
                Ok(())
            }) {
                return error.into_compile_error().into();
            }
        }
        if variant.attrs.iter().any(|attribute| {
            attribute.path().is_ident("error")
                && attribute
                    .parse_args::<Ident>()
                    .is_ok_and(|argument| argument == "transparent")
        }) {
            if number.is_some() || description.is_some() || expected || variant.fields.len() != 1 {
                return Error::new_spanned(
                    variant,
                    "a transparent variant takes one field and no `human` keys",
                )
                .into_compile_error()
                .into();
            }
            codes.push(quote! { Self::#name(ref error) => HumanError::code(error), });
            descriptions.push(quote! { Self::#name(ref error) => HumanError::description(error), });
            reportables
                .push(quote! { Self::#name(ref error) => HumanError::is_reportable(error), });
            continue;
        }
        let (Some(prefix), Some(number), Some(description)) =
            (prefix.as_deref(), number, description)
        else {
            return Error::new_spanned(
                variant,
                "add `code` and `description` to the variant and `prefix` to the enum",
            )
            .into_compile_error()
            .into();
        };
        if !numbers.insert(number) {
            return Error::new_spanned(variant, "this code is already used")
                .into_compile_error()
                .into();
        }
        let code = format!("{prefix}-{number:03}");
        let reportable = !expected;
        codes.push(quote! { Self::#name { .. } => #code.to_owned(), });
        descriptions.push(quote! { Self::#name { .. } => #description, });
        reportables.push(quote! { Self::#name { .. } => #reportable, });
        has_description = true;
    }
    let name = &input.ident;
    let translate = has_description.then(|| quote! { use crate::translation; });
    quote! {
        const _: () = {
            use crate::error::HumanError;
            #translate
            impl HumanError for #name {
                fn code(&self) -> String {
                    match *self {
                        #(#codes)*
                    }
                }
                fn description(&self) -> String {
                    match *self {
                        #(#descriptions)*
                    }
                }
                fn is_reportable(&self) -> bool {
                    match *self {
                        #(#reportables)*
                    }
                }
            }
        };
    }
    .into()
}
