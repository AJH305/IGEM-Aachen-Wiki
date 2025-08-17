use crate::components::ast::block_block::BlockBlockView;
use crate::components::ast::formatted_text::FormattedTextView;
use crate::components::ast::gallery::GalleryView;
use crate::components::ast::graphical::{GraphicView, GraphicsMatrixView, GraphicsSliderView};
use crate::components::ast::mono_block::MonoBlockView;
use crate::components::ast::quote::QuoteView;
use crate::components::ast::section::{SectionView, SubSectionView, SubSubSectionView};
use crate::components::ast::table::TableView;
use crate::components::basic::ContentWrapperParagraph;
use dioxus::prelude::*;
use aachen_ast::{Body, BodyElement};

#[component]
pub fn BodyView(body: Body) -> Element {
    rsx! {
        for element in body.elements {
            match element {
                BodyElement::Section { title, id } => {
                    rsx! {
                        SectionView { title, id }
                    }
                }
                BodyElement::SubSection { title, id } => {
                    rsx! {
                        SubSectionView { title, id }
                    }
                }
                BodyElement::SubSubSection { title, id } => {
                    rsx! {
                        SubSubSectionView { title, id }
                    }
                }
                BodyElement::FormattedText(text) => {
                    rsx! {
                        ContentWrapperParagraph {
                            FormattedTextView { text }
                        }
                    }
                }
                BodyElement::Quote { text, author } => {
                    rsx! {
                        QuoteView { text, author }
                    }
                }
                BodyElement::MonoBlock { text } => {
                    rsx! {
                        MonoBlockView { text }
                    }
                }
                BodyElement::Table { fields, caption } => {
                    rsx! {
                        TableView { fields, caption }
                    }
                }
                BodyElement::Graphic(graphic) => {
                    rsx! {
                        ContentWrapperParagraph {
                            GraphicView { standalone: true, graphic }
                        }
                    }
                }
                BodyElement::GraphicsMatrix { graphics } => {
                    rsx! {
                        ContentWrapperParagraph {
                            GraphicsMatrixView { graphics }
                        }
                    }
                }
                BodyElement::GraphicsSlider { graphics } => {
                    rsx! {
                        ContentWrapperParagraph {
                            GraphicsSliderView { graphics }
                        }
                    }
                }
                BodyElement::Gallery { images } => {
                    rsx! {
                        GalleryView { images }
                    }
                }
                BodyElement::BlockBlock { blocks } => {
                    rsx! {
                        ContentWrapperParagraph {
                            BlockBlockView { blocks }
                        }
                    }
                }
            }
        }
    }
}
