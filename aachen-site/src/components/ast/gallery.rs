use crate::components::ast::formatted_text::FormattedTextView;
use crate::components::basic::ContentWrapperParagraph;
use crate::ImageOverlayHandler;
use dioxus::prelude::*;
use aachen_ast::Image;

#[component]
pub fn GalleryView(images: Vec<Image>) -> Element {
    rsx! {
        ContentWrapperParagraph {
            div { class: "columns-[10rem] gap-4",
                for image in images {
                    GalleryImageView { image }
                }
            }
        }
    }
}

#[component]
fn GalleryImageView(image: Image) -> Element {
    let mut overlay: ImageOverlayHandler = use_context();

    rsx! {
        div { class: "relative mb-4 break-inside-avoid group overflow-hidden rounded-lg",
            img {
                src: "{image.url}",
                class: "max-w-full h-auto cursor-pointer",
                alt: if let Some(alt) = image.alt { "{alt}" },
                onclick: move |_evt: MouseEvent| overlay.open(image.url.clone()),
            }
            if let Some(caption) = image.caption {
                div { class: "absolute bottom-0 left-0 right-0 bg-gray-700 bg-opacity-75 text-white text-sm px-2 py-1 opacity-0 group-hover:opacity-100 transition-opacity duration-300",
                    FormattedTextView { text: caption }
                }
            }
        }
    }
}
