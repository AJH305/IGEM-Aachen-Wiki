use crate::components::basic::{CaptionView, Slider};
use crate::ImageOverlayHandler;
use dioxus::prelude::*;
use aachen_ast::{Float, Graphic, Image};

#[component]
pub fn GraphicView(
    #[props(default = false)] standalone: bool,
    #[props(default = false)] floating: bool,
    graphic: Graphic,
) -> Element {
    match graphic {
        Graphic::Image(image) => rsx! {
            div { class: "w-full flex flex-col items-center",
                ImageView { standalone, floating, image }
            }
        },
        Graphic::Video {
            aspect_ratio,
            url,
            caption,
            alt,
        } => rsx! {
            div { class: "w-full flex flex-col",
                iframe {
                    aspect_ratio: "{aspect_ratio}",
                    frame_border: 0,
                    scrolling: "no",
                    src: url,
                    alt: if let Some(alt) = alt { "{alt}" },
                }
                CaptionView { caption }
            }
        },
        Graphic::Plot {
            aspect_ratio,
            mathjax_config,
            id,
            script,
            caption,
            alt,
        } => rsx! {
            div { class: "w-full flex flex-col",
                div {
                    aspect_ratio: "{aspect_ratio}",
                    alt: if let Some(alt) = alt { "{alt}" },
                    script { "{mathjax_config}" }
                    div {
                        id: "{id}",
                        class: "plotly-graph-div w-full",
                        aspect_ratio: "{aspect_ratio}",
                    }
                    script { "{script}" }
                }
                CaptionView { caption }
            }
        },
    }
}

#[component]
pub fn ImageView(
    #[props(default = false)] standalone: bool,
    #[props(default = false)] floating: bool,
    image: Image,
) -> Element {
    let mut overlay: ImageOverlayHandler = use_context();

    let mut style = String::new();

    if standalone {
        if let Some(max_width) = image.max_width {
            style.push_str(&format!("max-width: {max_width}rem;"));
        } else {
            style.push_str("max-width: 100%;");
        }
    }

    if floating {
        if let Some(float) = image.float {
            match float {
                Float::None => style.push_str(" float: none;"),
                Float::Left => style.push_str(" float: left; margin-right: 1.5rem;"),
                Float::Right => style.push_str(" float: right; margin-left: 1.5rem;"),
            }
        } else {
            style.push_str(" float: none;");
        }
    }

    rsx! {
        div { class: "w-full flex flex-col", style: "{style}",
            img {
                src: "{image.url}",
                class: "h-auto cursor-pointer",
                class: if floating { "overflow-hidden rounded-lg shadow-lg" },
                alt: if let Some(alt) = image.alt { "{alt}" },
                onclick: move |_evt: MouseEvent| overlay.open(image.url.clone()),
            }
            CaptionView { caption: image.caption }
        }
    }
}

#[component]
pub fn GraphicsMatrixView(graphics: Vec<Graphic>) -> Element {
    rsx! {
        div { class: "grid grid-cols-1 lg:grid-cols-2 gap-4",
            for graphic in graphics {
                GraphicView { graphic }
            }
        }
    }
}

#[component]
pub fn GraphicsSliderView(graphics: Vec<Graphic>) -> Element {
    let elements = graphics
        .into_iter()
        .map(|graphic| {
            rsx! {
                GraphicView { graphic }
            }
        })
        .collect();

    rsx! {
        Slider { elements }
    }
}
