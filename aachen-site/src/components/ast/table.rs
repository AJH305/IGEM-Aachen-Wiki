use crate::components::ast::formatted_text::FormattedTextView;
use crate::components::basic::{Bold, CaptionView, ContentWrapperParagraph};
use dioxus::prelude::*;
use aachen_ast::FormattedText;

#[component]
pub fn TableView(
    fields: Vec<Vec<Option<FormattedText>>>,
    caption: Option<FormattedText>,
) -> Element {
    rsx! {
        ContentWrapperParagraph {
            div { class: "overflow-x-auto",
                table { class: "min-w-full table-auto border-collapse border border-gray-300",

                    for (row_idx , row) in fields.into_iter().enumerate() {
                        tr { class: if row_idx == 0 { "bg-gray-200".to_string() } else if row_idx % 2 == 0 { "bg-gray-100".to_string() } else { "bg-white".to_string() },

                            for col in row {
                                if row_idx == 0 {
                                    th { class: "px-4 py-2 text-left border border-gray-300",
                                        if let Some(field) = col {
                                            Bold {
                                                FormattedTextView { text: field }
                                            }
                                        }
                                    }
                                } else {
                                    td { class: "px-4 py-2 text-left border border-gray-300",
                                        if let Some(field) = col {
                                            FormattedTextView { text: field }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                CaptionView { caption }
            }
        }
    }
}
