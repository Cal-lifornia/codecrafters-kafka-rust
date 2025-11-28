use quote::{quote, quote_spanned};
use syn::{parse_quote, spanned::Spanned};

#[proc_macro_derive(KwpRead)]
pub fn kwp_read(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input: KwpType = syn::parse_macro_input!(input);
    let read = input.impl_read();
    quote! {
        #read
    }
    .into()
}

#[proc_macro_derive(KwpWrite)]
pub fn kwp_write(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input: KwpType = syn::parse_macro_input!(input);
    let write = input.impl_write();
    quote! {
        #write
    }
    .into()
}

struct KwpType {
    ident: syn::Ident,
    generics: syn::Generics,
    fields: Vec<syn::Field>,
}

impl syn::parse::Parse for KwpType {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        input.call(syn::Attribute::parse_outer)?;
        input.parse::<syn::Visibility>()?;
        input.parse::<syn::Token![struct]>()?;
        let ident: syn::Ident = input.parse()?;
        let generics = input.parse()?;
        let content;
        syn::braced!(content in input);
        let punct = content.parse_terminated(syn::Field::parse_named, syn::Token![,])?;
        let fields: Vec<syn::Field> = punct
            .pairs()
            .map(|pair| pair.into_value())
            .cloned()
            .collect();
        Ok(Self {
            ident,
            generics,
            fields,
        })
    }
}

impl KwpType {
    fn impl_write(&self) -> proc_macro2::TokenStream {
        let name = &self.ident;
        let generics = self.add_trait_bounds(quote! {crate::kwp_type::KwpWrite});
        let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
        let impl_stmt = quote! {
            impl #impl_generics crate::kwp_type::KwpWrite for #name #ty_generics #where_clause
        };
        let field_add = self.fields.iter().enumerate().map(|(idx, field)| {
            let field_name = &field.ident;
            if idx == 0 {
                quote_spanned! { field.span() =>
                    crate::kwp_type::KwpWrite::message_size(&self.#field_name)
                }
            } else {
                quote_spanned! { field.span() =>
                    + crate::kwp_type::KwpWrite::message_size(&self.#field_name)
                }
            }
        });
        let field_names = self.fields.iter().map(|field| {
            let field_name = &field.ident;
            quote_spanned! { field.span() =>
                #field_name
            }
        });
        quote! {
            #impl_stmt {
                fn message_size(&self) -> i32 {
                    #(#field_add)*
                }
                fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
                   #(crate::kwp_type::KwpWrite::write_to_buf(&self.#field_names, buf));*
                }
            }
        }
    }

    fn impl_read(&self) -> proc_macro2::TokenStream {
        let name = &self.ident;
        let generics = self.add_trait_bounds(quote! {crate::kwp_type::KwpRead});
        let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
        let impl_stmt = quote! {
            impl #impl_generics crate::kwp_type::KwpRead for #name #ty_generics #where_clause
        };

        let field_names = self.fields.iter().map(|field| {
            let field_name = &field.ident;
            quote_spanned! { field.span() =>
                #field_name
            }
        });
        quote! {
            #impl_stmt {
                fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
                    Ok(Self {
                        #(#field_names: crate::kwp_type::KwpRead::parse(input)?),*
                    })
                }
            }
        }
    }
    fn add_trait_bounds(&self, bounds: proc_macro2::TokenStream) -> syn::Generics {
        let mut generics = self.generics.clone();
        for param in &mut generics.params {
            if let syn::GenericParam::Type(ref mut type_param) = *param {
                type_param.bounds.push(parse_quote!(#bounds));
            }
        }
        generics
    }
}
