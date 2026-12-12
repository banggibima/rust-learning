// Crate proc-macro pendukung lesson advanced/13_procedural_macros.
//
// Proc-macro wajib berupa crate library terpisah dengan `proc-macro = true`
// karena compiler harus memuatnya sebagai plugin sebelum crate pemakai selesai
// dikompilasi. Di sinilah tiga jenis proc-macro didefinisikan:
// - derive           : `#[derive(Describe)]`
// - attribute        : `#[logged]`
// - function-like    : `name_of!(Ident)`
//
// Ketiganya berjalan saat kompilasi dan mengembalikan token, bukan nilai
// runtime. `syn` mem-parse token menjadi AST, `quote` merakit token baru.

use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, ItemFn, parse_macro_input};

/// Derive macro: membuat `fn describe(&self) -> String` yang menyebut nama tipe
/// beserta setiap field-nya. Nama field diambil dari AST, bukan di-hardcode.
#[proc_macro_derive(Describe)]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let fields: Vec<_> = match &input.data {
        syn::Data::Struct(data) => data
            .fields
            .iter()
            .map(|field| {
                let ident = field
                    .ident
                    .as_ref()
                    .expect("Describe hanya mendukung struct bernama");
                let label = ident.to_string();
                quote! { format!("{}={:?}", #label, self.#ident), }
            })
            .collect(),
        _ => Vec::new(),
    };

    let body = if fields.is_empty() {
        quote! { String::from(stringify!(#name)) }
    } else {
        quote! {
            let parts: Vec<String> = vec![#(#fields)*];
            format!("{} {{ {} }}", stringify!(#name), parts.join(", "))
        }
    };

    quote! {
        impl #name {
            /// Ringkasan field yang dihasilkan oleh `#[derive(Describe)]`.
            pub fn describe(&self) -> String {
                #body
            }
        }
    }
    .into()
}

/// Attribute macro: membungkus badan fungsi dengan log masuk/keluar tanpa
/// mengubah signature maupun isi aslinya. Log keluar memakai guard yang
/// di-drop, jadi tetap tercetak walau fungsi memakai `return` lebih awal.
#[proc_macro_attribute]
pub fn logged(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut function = parse_macro_input!(item as ItemFn);
    let name = function.sig.ident.clone();
    let body = function.block;

    function.block = Box::new(syn::parse_quote!({
        struct __LogGuard;
        impl ::core::ops::Drop for __LogGuard {
            fn drop(&mut self) {
                println!("  [keluar] {}", stringify!(#name));
            }
        }
        let _guard = __LogGuard;
        println!("  [masuk] {}", stringify!(#name));
        #body
    }));

    quote!(#function).into()
}

/// Function-like macro: menerima satu identifier dan menghasilkan string
/// literal berisi nama identifier tersebut.
#[proc_macro]
pub fn name_of(input: TokenStream) -> TokenStream {
    let ident = parse_macro_input!(input as syn::Ident);
    let text = ident.to_string();
    quote!(#text).into()
}
