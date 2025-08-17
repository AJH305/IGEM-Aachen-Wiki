use crate::components::ast::formatted_text::FormattedTextView;
use crate::components::basic::ContentWrapper;
use dioxus::prelude::*;
use aachen_ast::FormattedText;

#[component]
pub fn SectionView(title: FormattedText, id: String) -> Element {
    rsx! {
        ContentWrapper {
            div { class: "text-4xl font-bold mt-12 mb-6", id: "{id}",
                FormattedTextView { text: title }
            }
        }
    }
}

#[component]
pub fn SubSectionView(title: FormattedText, id: String) -> Element {
    rsx! {
        ContentWrapper {
            div { class: "text-3xl font-semibold mt-10 mb-4", id: "{id}",
                FormattedTextView { text: title }
            }
        }
    }
}

#[component]
pub fn SubSubSectionView(title: FormattedText, id: String) -> Element {
    rsx! {
        ContentWrapper {
            div { class: "text-2xl font-medium mt-8 mb-3", id: "{id}",
                FormattedTextView { text: title }
            }
        }
    }
}
