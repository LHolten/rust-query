use std::collections::BTreeSet;

use heck::ToSnakeCase;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{ext::IdentExt, ItemEnum};

pub fn expand_refinement(item: ItemEnum) -> Result<TokenStream, syn::Error> {
    let item_ident = item.ident;
    let mut check = BTreeSet::new();
    let mut variant_names = Vec::new();
    let mut variant_idents = Vec::new();
    for variant in item.variants {
        let name = variant.ident.unraw().to_string().to_snake_case();
        if !check.insert(name.clone()) {
            return Err(syn::Error::new_spanned(
                variant.ident,
                format!("another variant already has the same snake_case name: {name}",),
            ));
        }
        variant_names.push(name);
        variant_idents.push(variant.ident);
        if !variant.fields.is_empty() {
            return Err(syn::Error::new_spanned(
                variant.fields,
                "fields are not supported",
            ));
        }
    }

    let check: Vec<_> = check.iter().map(|x| format!("'{x}'")).collect();
    let check = check.join(", ");
    let check = format!("{{col}} IN ({check})");

    Ok(quote! {
        ::rust_query::private::refinement_typ!(
            #item_ident,
            ::std::string::String,
            |val| match val {#(
                #item_ident::#variant_idents => #variant_names,
            )*}
            .to_owned(),
            |value| match value {
                #(
                    #variant_names => #item_ident::#variant_idents,
                )*
                _ => unreachable!(),
            },
            |col| format!(#check),
        );
    })
}
