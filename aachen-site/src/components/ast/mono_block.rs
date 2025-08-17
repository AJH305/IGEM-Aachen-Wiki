use crate::components::basic::ContentWrapperParagraph;
use dioxus::prelude::*;

#[component]
pub fn MonoBlockView(text: String) -> Element {
    rsx! {
        ContentWrapperParagraph {
            pre { class: "bg-gray-100 rounded p-4 overflow-auto",
                code { class: "font-mono", "{text}" }
            }
        }
    }
}
