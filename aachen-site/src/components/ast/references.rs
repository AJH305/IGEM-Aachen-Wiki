use crate::components::ast::section::SectionView;
use crate::components::basic::{Bold, ContentWrapper, ExternalLink, Italic};
use crate::NavigationHandler;
use dioxus::prelude::*;
use aachen_ast::ReferenceDetails;

#[component]
pub fn ReferenceView(reference_id: u32) -> Element {
    let handler: NavigationHandler = use_context();

    rsx! {
        span {
            class: "italic text-green-700 cursor-pointer",
            onclick: move |_evt: MouseEvent| handler.call("references".into()),
            "{reference_id}"
        }
    }
}

#[component]
pub fn ReferencesView(reference_ids: Vec<u32>) -> Element {
    let references_it = reference_ids
        .into_iter()
        .flat_map(|reference_id| {
            vec![
                rsx! {
                    ", "
                },
                rsx! {
                    ReferenceView { reference_id }
                },
            ]
        })
        .skip(1);

    rsx! {
        for reference in references_it {
            {reference}
        }
    }
}

#[component]
pub fn ReferencesDetailsView(references: Vec<ReferenceDetails>) -> Element {
    let mut expanded = use_signal(|| false);

    rsx! {
        SectionView { title: "References".into(), id: "references".to_string() }
        ContentWrapper {
            div {
                class: "relative overflow-hidden",
                class: if expanded() { "max-h-none" } else { "max-h-48" },

                for (id , reference) in references.into_iter().enumerate() {
                    ReferenceDetailsView { id, reference }
                }

                if !expanded() {
                    div { class: "absolute inset-x-0 bottom-0 h-24 bg-gradient-to-t from-white" }
                }
            }

            Bold {
                button {
                    class: "mt-4 underline",
                    onclick: move |_evt: MouseEvent| expanded.toggle(),
                    aria_expanded: "{expanded()}",
                    if expanded() {
                        "Show Less"
                    } else {
                        "Show All References"
                    }
                }
            }
        }
    }
}

#[component]
fn ReferenceDetailsView(id: usize, reference: ReferenceDetails) -> Element {
    let id = id + 1;
    rsx! {
        div { class: "flex flex-row gap-4 items-start mb-4",
            div { class: "flex-none bg-green-700 text-white font-bold rounded-full w-8 h-8 flex items-center justify-center",
                "{id}"
            }

            div { class: "flex-grow",
                match reference {
                    ReferenceDetails::Doi { doi, authors, title, publisher, publish_year } => {
                        rsx! {
                            div { class: "text-lg font-semibold",
                                "{authors}."
                                Italic { " {title}." }
                            }
                            div { class: "text-sm", "{publisher}, {publish_year}." }
                            div { class: "text-sm space-x-4 mt-1",
                                ExternalLink { url: format!("https://doi.org/{}", doi), "Crossref" }
                                ExternalLink { url: format!("https://scholar.google.com/scholar_lookup?doi={}", doi), "Google Scholar" }
                            }
                        }
                    }
                    ReferenceDetails::Isbn { url, authors, title, publisher, publish_year, .. } => {
                        rsx! {
                            div { class: "text-lg font-semibold",
                                "{authors}."
                                Italic { " {title}." }
                            }
                            div { class: "text-sm", "{publisher}, {publish_year}." }
                            div { class: "text-sm space-x-4 mt-1",
                                ExternalLink { url, "OpenLibrary" }
                            }
                        }
                    }
                    ReferenceDetails::Web { author, title, url } => {
                        rsx! {
                            div { class: "text-lg font-semibold",
                                "{author}."
                                Italic { " {title}." }
                            }
                            div { class: "text-sm space-x-4 mt-1",
                                ExternalLink { url, "Website" }
                            }
                        }
                    }
                }
            }
        }
    }
}
