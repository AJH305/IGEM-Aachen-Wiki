use crate::components::ast::graphical::ImageView;
use crate::components::ast::lists::{EnumerationView, ListingView};
use crate::components::ast::references::{ReferenceView, ReferencesView};
use crate::components::basic::{Bold, ExternalLink, InternalLink, Italic, Mono, Protected};
use crate::Route;
use dioxus::prelude::*;
use aachen_ast::{FormattedText, FormattedTextElement};

#[component]
pub fn FormattedTextView(text: FormattedText) -> Element {
    rsx! {
        for element in text.elements {
            match element {
                FormattedTextElement::Break => {
                    rsx! {
                        br {}
                    }
                }
                FormattedTextElement::Phrase { phrase } => {
                    rsx! {
                    "{phrase}"
                    }
                }
                FormattedTextElement::Protected { content } => {
                    rsx! {
                        Protected {
                            FormattedTextView { text: content }
                        }
                    }
                }
                FormattedTextElement::Italic { content } => {
                    rsx! {
                        Italic {
                            FormattedTextView { text: content }
                        }
                    }
                }
                FormattedTextElement::Bold { content } => {
                    rsx! {
                        Bold {
                            FormattedTextView { text: content }
                        }
                    }
                }
                FormattedTextElement::Mono { content } => {
                    rsx! {
                        Mono {
                            FormattedTextView { text: content }
                        }
                    }
                }
                FormattedTextElement::InternalLink { path, content } => {
                    rsx! {
                        InternalLink { to: Route::from_route_segment(&path).unwrap(),
                            FormattedTextView { text: content }
                        }
                    }
                }
                FormattedTextElement::ExternalLink { url, content } => {
                    rsx! {
                        ExternalLink { url,
                            FormattedTextView { text: content }
                        }
                    }
                }
                FormattedTextElement::Reference { reference_id } => {
                    rsx! {
                        "("
                        ReferenceView { reference_id }
                        ")"
                    }
                }
                FormattedTextElement::References { reference_ids } => {
                    rsx! {
                        "("
                        ReferencesView { reference_ids }
                        ")"
                    }
                }
                FormattedTextElement::Listing { entries } => {
                    rsx! {
                        ListingView { entries }
                    }
                }
                FormattedTextElement::Enumeration { entries } => {
                    rsx! {
                        EnumerationView { entries }
                    }
                }
                FormattedTextElement::Image(image) => {
                    rsx! {
                        ImageView { standalone: true, floating: true, image }
                    }
                }
            }
        }
    }
}
