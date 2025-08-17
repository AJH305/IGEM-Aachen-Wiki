use quote::{quote, ToTokens};
use syn::parse::{Parse, ParseStream};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HandmadeWebPage {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum WebPage {
    Generated(aachen_ast::WebPage),
    Handmade(HandmadeWebPage),
}

pub(crate) struct GeneratePagesInput {
    pub(crate) pages_dir: String,
    pub(crate) handmade_pages: Vec<HandmadeWebPage>,
    pub(crate) special_routes: proc_macro2::TokenStream,
}

impl Parse for GeneratePagesInput {
    fn parse(input: ParseStream) -> syn::parse::Result<Self> {
        // Parse the first argument as a string literal (pages dir)
        let pages_dir = input.parse::<syn::LitStr>()?.value();

        // Parse the comma separating the arguments
        let _comma: syn::Token![,] = input.parse()?;

        // Parse the second argument as a token stream inside brackets (handmade_pages)
        let handmade_pages: Vec<HandmadeWebPage> = {
            let content;
            syn::bracketed!(content in input);
            let mut pages = Vec::new();
            while !content.is_empty() {
                let tuple_content;
                syn::parenthesized!(tuple_content in content);

                // Parse the name and path from the tuple
                let name: syn::LitStr = tuple_content.parse()?;
                let _comma: syn::Token![,] = tuple_content.parse()?; // Comma between name and path
                let path: syn::LitStr = tuple_content.parse()?;

                // Create the WebPage struct with name and path, header and body are None
                pages.push(HandmadeWebPage {
                    name: name.value(),
                    path: path.value(),
                });

                // If there's a comma after the tuple, consume ir, otherwise break
                if content.peek(syn::Token![,]) {
                    let _comma: syn::Token![,] = content.parse()?;
                } else {
                    break;
                }
            }
            pages
        };

        // Parse the comma separating the arguments
        let _comma: syn::Token![,] = input.parse()?;

        // Parse the third argument as a token stream inside brackets (special_routes)
        let special_routes: proc_macro2::TokenStream = {
            let content;
            syn::bracketed!(content in input);
            content.parse()?
        };

        Ok(GeneratePagesInput {
            pages_dir,
            handmade_pages,
            special_routes,
        })
    }
}

pub(crate) fn generate_routes(pages: &[WebPage]) -> Vec<proc_macro2::TokenStream> {
    let mut routes = Vec::new();

    for page in pages {
        match page {
            WebPage::Generated(aachen_ast::WebPage { name, path, .. })
            | WebPage::Handmade(HandmadeWebPage { name, path }) => {
                let function_name = syn::Ident::new(name, proc_macro2::Span::call_site());
                let page_path = format!("{path}#:url_fragment");

                // Generate enum variant with route attribute
                let route = quote! {
                    #[route(#page_path)]
                    #function_name { url_fragment: String },
                };
                routes.push(route);
            }
        }
    }

    routes
}

pub(crate) fn generate_functions(pages: &[WebPage]) -> Vec<proc_macro2::TokenStream> {
    let mut functions = Vec::new();

    for page in pages {
        // skip handmade pages
        if let WebPage::Generated(page) = page {
            let name = &page.name;
            let function_name = syn::Ident::new(name, proc_macro2::Span::call_site());
            let mut page_tokens = proc_macro2::TokenStream::new();
            page.to_tokens(&mut page_tokens);

            // Generate component function
            let function = quote! {
                #[component]
                fn #function_name(url_fragment: ReadOnlySignal<String>) -> Element {
                    generate_context!(#name);

                    let page = #page_tokens;
                    rsx! {
                        ImageOverlay { url }

                        WebPageView { page }
                    }
                }
            };
            functions.push(function);
        }
    }

    functions
}
