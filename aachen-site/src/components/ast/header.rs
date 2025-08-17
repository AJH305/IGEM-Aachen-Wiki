use crate::components::ast::formatted_text::FormattedTextView;
use crate::components::basic::{ContentWrapper, InternalLink, MainContent};
use crate::Route;
use dioxus::prelude::*;
use aachen_ast::Header;

#[component]
pub fn HeaderView(header: Header) -> Element {
    rsx! {
        document::Title { "{header.title} | Aachen - iGEM 2025" }

        header { class: "w-full flex flex-col items-center",

            if let Some(image_url) = &header.image {
                div { class: "w-full",
                    img { src: "{image_url}", class: "w-full h-auto" }
                }
            }

            MainContent {
                left: rsx! { "" },
                right: rsx! {
                    ContentWrapper {
                        div { class: "text-xs my-4 text-gray-600 font-light",
                            for (parent_title , parent_path) in header.parents {
                                InternalLink { to: Route::from_route_segment(&parent_path).unwrap(), "{parent_title}" }
                                span { class: "font-faSolid", "  " }
                            }
                            "{header.title}"
                        }
                        div { class: "text-5xl font-bold mt-8 mb-4",
                            FormattedTextView { text: header.title }
                        }
                        if let Some(subtitle) = header.subtitle {
                            div { class: "text-3xl font-light mb-8",
                                FormattedTextView { text: subtitle }
                            }
                        }
                    }
                },
            }
        }
    }
}
