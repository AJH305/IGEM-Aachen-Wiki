use crate::components::ast::formatted_text::FormattedTextView;
use crate::components::basic::ContentWrapperParagraph;
use dioxus::prelude::*;
use aachen_ast::FormattedText;

#[component]
pub fn QuoteView(text: FormattedText, author: FormattedText) -> Element {
    rsx! {
        ContentWrapperParagraph {
            div { class: "p-4 bg-gray-100 text-gray-700 rounded-2xl",
                blockquote { class: "text-xl italic leading-relaxed mx-12",
                    span { class: "font-faSolid mr-2", "" }
                    FormattedTextView { text }
                    span { class: "font-faSolid ml-2 ", "" }
                }
                div { class: "mt-4 text-right font-bold text-gray",
                    "- "
                    FormattedTextView { text: author }
                }
            }
        }
    }
}
