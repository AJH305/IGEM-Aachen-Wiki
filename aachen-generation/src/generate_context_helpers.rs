use quote::quote;
use syn::parse::{Parse, ParseStream};

pub(crate) struct GenerateContextInput {
    pub(crate) name: String,
}

impl Parse for GenerateContextInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name = input.parse::<syn::LitStr>()?.value();

        Ok(GenerateContextInput { name })
    }
}

pub(crate) fn generate_navigation_handler(
    input: &GenerateContextInput,
) -> proc_macro2::TokenStream {
    let function_name = syn::Ident::new(&input.name, proc_macro2::Span::call_site());

    quote! {
        let scroll_to = |id: String| {
            if !id.is_empty() {
                let window = window().expect("Failed to get navigation window");
                let document = window.document().expect("Failed to get navigation document");
                let body = document.body().expect("Failed to get navigation body");

                if let Some(element) = document.get_element_by_id(&id) {
                    let offset = if let Some(navbar) = document.get_element_by_id("navbar") {
                        let navbar_height = navbar.get_bounding_client_rect().height();
                        (navbar_height / 5.0) * 6.0
                    } else {
                        96.0 // default value in case 1rem = 16px
                    };

                    let body_rect = body.get_bounding_client_rect();
                    let element_rect = element.get_bounding_client_rect();

                    let element_position = element_rect.top() - body_rect.top();
                    let offset_position = element_position - offset;

                    let options = ScrollToOptions::new();
                    options.set_top(offset_position);

                    window.scroll_to_with_scroll_to_options(&options);
                }
            }
        };

        // use_effect is needed in case the element in question isn't rendered yet
        use_effect(move || {
            scroll_to(url_fragment());
        });

        let handler = NavigationHandler(Rc::new(move |new_fragment: String| {
            if new_fragment == url_fragment() {
                scroll_to(new_fragment);
            } else {
                navigator().replace(Route::#function_name { url_fragment: new_fragment });
            }
        }));

        use_context_provider(|| handler);
    }
}

pub(crate) fn generate_image_overlay() -> proc_macro2::TokenStream {
    quote! {
        let url = use_signal(|| String::new());
        let overlay_handler = ImageOverlayHandler(url);
        use_context_provider(|| overlay_handler);
    }
}
