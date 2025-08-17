use crate::components::ast::formatted_text::FormattedTextView;
use crate::Route;
use dioxus::prelude::*;
use dioxus::web::WebEventExt;
use aachen_ast::{FormattedText, Url};
use web_sys::ScrollToOptions;

pub fn LogoHome() -> Element {
    rsx! {
        Link {
            to: Route::Home {
                url_fragment: String::new(),
            },
            div { class: "flex flex-row items-center gap-2",
                img {
                    class: " h-16",
                    src: "https://static.igem.wiki/teams/5587/images/original-logo-canva-transparent.webp",
                }
                
            }
        }
    }
}

#[component]
pub fn Paragraph(children: Element) -> Element {
    rsx! {
        p { class: "mb-3", {children} }
    }
}

#[component]
pub fn ContentWrapper(children: Element) -> Element {
    rsx! {
        div { class: "px-8 w-full flex flex-col items-center lg:items-start",
            div { class: "w-full max-w-3xl", {children} }
        }
    }
}

#[component]
pub fn MainContent(left: Element, right: Element) -> Element {
    rsx! {
        div { class: "w-full relative grid grid-cols-1 lg:grid-cols-12 gap-4",
            div { class: "hidden lg:block lg:col-span-4 m-4", {left} }

            div { class: "lg:col-span-8", {right} }
        }
    }
}

#[component]
pub fn ContentWrapperParagraph(children: Element) -> Element {
    rsx! {
        ContentWrapper {
            Paragraph { children }
        }
    }
}

#[component]
pub fn Protected(children: Element) -> Element {
    rsx! {
        span { class: "whitespace-nowrap break-keep hyphens-none", {children} }
    }
}

#[component]
pub fn Italic(children: Element) -> Element {
    rsx! {
        span { class: "italic", {children} }
    }
}

#[component]
pub fn Bold(children: Element) -> Element {
    rsx! {
        span { class: "font-bold text-green-700", {children} }
    }
}

#[component]
pub fn Mono(children: Element) -> Element {
    rsx! {
        code { class: "font-mono bg-gray-100 rounded px-1", {children} }
    }
}

#[component]
pub fn InternalLink(#[props(into)] to: NavigationTarget, children: Element) -> Element {
    rsx! {
        Link { class: "link transition duration-300", to, {children} }
    }
}

#[component]
pub fn ExternalLink(#[props(into)] url: Url, children: Element) -> Element {
    rsx! {
        a {
            class: "after:content-['_'] after:font-faSolid after:font-black link transition duration-300",
            href: url,
            target: "_blank",
            rel: "noopener noreferrer",
            {children}
        }
    }
}

#[component]
pub fn CaptionView(caption: Option<FormattedText>) -> Element {
    rsx! {
        if let Some(caption) = caption {
            div { class: "mt-2 italic text-gray-600",
                FormattedTextView { text: caption }
            }
        }
    }
}

#[component]
pub fn ImageOverlay(url: Signal<String>) -> Element {
    let document = web_sys::window().unwrap().document().unwrap();
    let body = document.body().unwrap();

    // disable scrolling while overlay is open
    if url().is_empty() {
        body.class_list().remove_1("overflow-hidden").unwrap();
    } else {
        body.class_list().add_1("overflow-hidden").unwrap();
    }

    rsx! {
        if !url().is_empty() {
            div {
                class: "fixed inset-0 p-4 z-50 flex items-center justify-center bg-white cursor-pointer",
                onclick: move |_evt: MouseEvent| url.set(String::new()),
                button { class: "font-faSolid absolute top-0 right-0 p-8 w-12 h-12 flex items-center justify-center text-black text-[2rem]",
                    ""
                }
                img { src: "{url}", class: "w-full h-full object-contain" }
            }
        }
    }
}

#[component]
pub fn Slider(elements: Vec<Element>) -> Element {
    let elements: Vec<Element> = vec![rsx! {
        div { class: "pb-96 bg-transparent pointer-events-none" }
    }]
    .into_iter()
    .chain(elements.iter().cloned())
    .chain(
        vec![rsx! {
            div { class: "pb-96 bg-transparent pointer-events-none" }
        }]
        .into_iter(),
    )
    .collect();

    let min_index = 1;
    let max_index = elements.len() - 2;

    let mut list: Signal<Option<web_sys::Element>> = use_signal(|| None);
    let mut current_index: Signal<usize> = use_signal(|| min_index);

    let scroll_to_new_index = move |new_index: usize| async move {
        let list = list().unwrap();

        let element_width: f64 = list
            .first_element_child()
            .unwrap()
            .get_bounding_client_rect()
            .width();
        let index: f64 = new_index as f64;

        let options = ScrollToOptions::new();
        options.set_behavior(web_sys::ScrollBehavior::Smooth);
        options.set_left(element_width * index);

        list.scroll_to_with_scroll_to_options(&options);
    };

    let update_index = move || async move {
        let list = list().unwrap();

        let scroll_left = f64::from(list.scroll_left());

        let element_width: f64 = list
            .first_element_child()
            .unwrap()
            .get_bounding_client_rect()
            .width();

        let new_index = (scroll_left / element_width).round() as usize;
        if new_index >= min_index && new_index <= max_index && new_index != current_index() {
            current_index.set(new_index);
        }
    };

    rsx! {
        div { class: "px-8 w-full flex flex-col items-center",
            div { class: "text-center text-lg font-bold",
                "{current_index()} / {elements.len() - 2}"
            }
            div { class: "relative w-full max-w-7xl overflow-hidden",
                ul {
                    class: "flex gap-4 p-4 list-none overflow-x-scroll snap-x snap-mandatory items-center no-scrollbar",
                    onmounted: move |evt: MountedEvent| async move {
                        list.set(Some(evt.data().as_web_event()));
                        scroll_to_new_index(current_index()).await;
                    },
                    onscroll: move |_evt: ScrollEvent| async move {
                        update_index().await;
                    },
                    for (idx , element) in elements.into_iter().enumerate() {
                        li {
                            class: "shrink-0 w-4/5",
                            class: if idx < min_index || idx > max_index { "snap-align-none" } else { "snap-center" },
                            {element}
                        }
                    }
                }

                button {
                    class: "font-faSolid absolute top-1/2 -translate-y-1/2 left-2.5 bg-gray-200 rounded p-2.5 disabled:opacity-50",
                    disabled: current_index() == min_index,
                    onclick: move |_evt: MouseEvent| async move {
                        scroll_to_new_index(current_index() - 1).await;
                    },
                    ""
                }

                button {
                    class: "font-faSolid absolute top-1/2 -translate-y-1/2 right-2.5 bg-gray-200 rounded p-2.5 disabled:opacity-50",
                    disabled: current_index() == max_index,
                    onclick: move |_evt: MouseEvent| async move {
                        scroll_to_new_index(current_index() + 1).await;
                    },
                    ""
                }
            }
        }
    }
}
