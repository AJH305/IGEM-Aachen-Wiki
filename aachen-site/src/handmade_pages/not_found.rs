use crate::components::ast::header::HeaderView;
use crate::components::navbar::Navbar;
use dioxus::prelude::*;
use aachen_ast::{FormattedText, FormattedTextElement, Header};

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    let subtitle = FormattedText {
        elements: vec![
            FormattedTextElement::Phrase {
                phrase: "Oh no, you got lost :/ Do you want to ".into(),
            },
            FormattedTextElement::InternalLink {
                path: "/".to_string(),
                content: "Go Home".into(),
            },
            FormattedTextElement::Phrase { phrase: "?".into() },
        ],
    };
    rsx! {
        Navbar {}
        HeaderView {
            header: Header {
                title: "404 – Page Not Found".into(),
                subtitle: Some(subtitle),
                image: None,
                parents: vec![("Home".into(), "/".into())],
            },
        }
    }
}
