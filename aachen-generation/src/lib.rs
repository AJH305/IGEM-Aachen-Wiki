mod content_parser;
mod extensions;
mod file_parser;
mod generate_context_helpers;
mod generate_pages_helpers;
mod ir;
mod ir_to_ast;
mod parents;
mod plots;
mod references;
mod validation;

use crate::file_parser::get_processed_validated_pages;
use crate::generate_context_helpers::{
    generate_image_overlay, generate_navigation_handler, GenerateContextInput,
};
use crate::generate_pages_helpers::{
    generate_functions, generate_routes, GeneratePagesInput, WebPage,
};
use quote::quote;
use std::path::Path;

#[proc_macro]
pub fn generate_context(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = syn::parse_macro_input!(input as GenerateContextInput);

    let navigation_handler = generate_navigation_handler(&input);
    let image_overlay = generate_image_overlay();

    let expanded = quote! {
        use crate::Route;
        use crate::NavigationHandler;
        use crate::ImageOverlayHandler;
        use crate::components::basic::ImageOverlay;
        use std::rc::Rc;
        use web_sys::window;
        use web_sys::ScrollToOptions;
        use web_sys::wasm_bindgen::closure::Closure;
        use web_sys::wasm_bindgen::JsCast;

        #navigation_handler

        #image_overlay
    };

    proc_macro::TokenStream::from(expanded)
}

#[proc_macro]
pub fn generate_pages(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = syn::parse_macro_input!(input as GeneratePagesInput);
    let pages_dir = input.pages_dir;
    #[cfg(debug_assertions)]
    println!("Pages directory: '{pages_dir}'");
    let handmade_pages = input.handmade_pages;
    #[cfg(debug_assertions)]
    println!("Handmade pages: '{handmade_pages:?}'");
    let special_routes = input.special_routes;
    #[cfg(debug_assertions)]
    println!("Special routes: '{special_routes}'");

    let pages: Vec<WebPage> = handmade_pages
        .iter()
        .cloned()
        .map(WebPage::Handmade)
        .chain(
            get_processed_validated_pages(Path::new(&pages_dir), &handmade_pages)
                .into_iter()
                .map(WebPage::Generated),
        )
        .collect();

    let routes = generate_routes(&pages);
    let functions = generate_functions(&pages);

    let expanded = quote! {
        #[derive(Routable, Clone, Debug, PartialEq)]
        enum Route {
            #(#routes)*
            #special_routes
        }

        #(#functions)*
    };

    proc_macro::TokenStream::from(expanded)
}
