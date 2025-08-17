use crate::components::ast::formatted_text::FormattedTextView;
use crate::components::basic::Bold;
use dioxus::prelude::*;
use aachen_ast::Block;

#[component]
pub fn BlockBlockView(blocks: Vec<Block>) -> Element {
    rsx! {
        div { class: "w-full flex flex-wrap justify-center gap-4",
            for block in blocks {
                div { class: "w-full sm:w-[calc(50%-0.5rem)] lg:w-[calc(33.3%-0.667rem)] flex",
                    BlockView { block }
                }
            }
        }
    }
}

#[component]
pub fn BlockView(block: Block) -> Element {
    rsx! {
        div { class: "w-full rounded-lg overflow-hidden shadow-lg flex flex-col",
            div { class: "relative w-full", style: "padding-top: 100%;", // use this instead together with absolute positioning
                img {
                    class: "absolute top-0 left-0 w-full h-full object-cover transition-opacity duration-300",
                    src: "{block.image}",
                }
                if let Some(hover_image) = block.hover_image {
                    img {
                        class: "absolute top-0 left-0 w-full h-full object-cover transition-opacity duration-300 opacity-0 hover:opacity-100",
                        src: "{hover_image}",
                    }
                }
            }
            div { class: "w-full h-full p-4 bg-gray-200 flex flex-col",
                div { class: "text-lg",
                    Bold {
                        FormattedTextView { text: block.title }
                    }
                }
                div { class: "text-base",
                    FormattedTextView { text: block.text }
                }
            }
        }
    }
}
