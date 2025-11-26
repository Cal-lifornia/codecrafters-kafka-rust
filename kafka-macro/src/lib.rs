use quote::{quote, quote_spanned};
use syn::spanned::Spanned;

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
    fields: Vec<syn::Field>,
}

impl syn::parse::Parse for KwpType {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        input.call(syn::Attribute::parse_outer)?;
        input.parse::<syn::Visibility>()?;
        input.parse::<syn::Token![struct]>()?;
        let ident: syn::Ident = input.parse()?;
        let content;
        syn::braced!(content in input);
        let punct = content.parse_terminated(syn::Field::parse_named, syn::Token![,])?;
        let fields: Vec<syn::Field> = punct
            .pairs()
            .map(|pair| pair.into_value())
            .cloned()
            .collect();
        Ok(Self { ident, fields })
    }
}

impl KwpType {
    fn impl_write(&self) -> proc_macro2::TokenStream {
        let field_add = self.fields.iter().enumerate().map(|(idx, field)| {
            let field_name = &field.ident;
            if idx == 0 {
                quote_spanned! { field.span() =>
                    crate::kwp::kwp_type::KwpWrite::message_size(&self.#field_name)
                }
            } else {
                quote_spanned! { field.span() =>
                    + crate::kwp::kwp_type::KwpWrite::message_size(&self.#field_name)
                }
            }
        });
        let field_names = self.fields.iter().map(|field| {
            let field_name = &field.ident;
            quote_spanned! { field.span() =>
                #field_name
            }
        });
        let name = &self.ident;
        quote! {
            impl crate::kwp::kwp_type::KwpWrite for #name {
                fn message_size(&self) -> i32 {
                    #(#field_add)*
                }
                fn write_to_buf(&self, buf: &mut impl bytes::BufMut) {
                   #(crate::kwp::kwp_type::KwpWrite::write_to_buf(&self.#field_names, buf));*
                }
            }
        }
    }

    fn impl_read(&self) -> proc_macro2::TokenStream {
        let field_names = self.fields.iter().map(|field| {
            let field_name = &field.ident;
            quote_spanned! { field.span() =>
                #field_name
            }
        });
        let name = &self.ident;
        quote! {
            impl crate::kwp::kwp_type::KwpRead for #name {
                fn parse(input: &mut &[u8]) -> std::io::Result<Self> {
                    Ok(Self {
                        #(#field_names: crate::kwp::kwp_type::KwpRead::parse(input)?),*
                    })
                }
            }
        }
    }
}
