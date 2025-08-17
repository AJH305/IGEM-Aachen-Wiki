use crate::components::ast::formatted_text::FormattedTextView;
use crate::components::basic::Bold;
use dioxus::prelude::*;
use aachen_ast::FormattedText;

#[component]
pub fn ListingView(entries: Vec<FormattedText>) -> Element {
    rsx! {
        ul { class: "list-none",
            for entry in entries {
                li { class: "mb-[0.5em] ml-[1.5em]",
                    span { class: "inline-block w-[1.5em] -ml-[1.5em]",
                        Bold { "• " }
                    }
                    FormattedTextView { text: entry }
                }
            }
        }
    }
}

#[component]
pub fn EnumerationView(entries: Vec<FormattedText>) -> Element {
    rsx! {
        ol { class: "list-none",
            for (index , entry) in entries.into_iter().enumerate() {
                li { class: "mb-[0.5em] ml-[1.5em]",
                    span { class: "inline-block w-[1.5em] -ml-[1.5em]",
                        Bold { "{index + 1}. " }
                    }
                    FormattedTextView { text: entry }
                }
            }
        }
    }
}
