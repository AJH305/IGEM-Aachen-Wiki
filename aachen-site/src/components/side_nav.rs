use crate::NavigationHandler;
use dioxus::prelude::*;
use aachen_ast::{BodyElement, WebPage};
use web_sys::wasm_bindgen::closure::Closure;
use web_sys::wasm_bindgen::JsCast;
use web_sys::window;

#[component]
pub fn DesktopSideNavView(sections: Vec<SideNavSection>) -> Element {
    rsx! {
        div { class: "sticky top-24 max-h-[calc(100dvh-6rem)] overflow-y-auto ml-16 pb-8",
            span { class: "font-bold text-gray-700", "Contents" }
            SideNavSectionsView {
                sections,
                level: 0,
                prefix: "desktop-side-nav-".to_string(),
                expanded: None,
            }
        }
    }
}

#[component]
pub fn MobileSideNavView(sections: Vec<SideNavSection>) -> Element {
    let mut closure_keeper = use_signal(|| None);

    {
        let sections_clone = sections.clone();
        use_effect(move || {
            let window = window().expect("Failed to get side nav window");
            let document = window.document().expect("Failed to get side nav document");

            let ids_rev: Vec<(String, String, String)> = sections_clone
                .iter()
                .flat_map(SideNavSection::collect_ids)
                .map(|id| {
                    (
                        id.clone(),
                        format!("mobile-side-nav-{id}"),
                        format!("desktop-side-nav-{id}"),
                    )
                })
                .rev()
                .collect();

            let closure = Closure::wrap(Box::new(move || {
                let remove_style = move |element: web_sys::Element| {
                    element.remove_attribute("style").unwrap_or_else(|_| {
                        web_sys::console::log_1(&"Failed to remove side nav style".into());
                    });
                };

                let add_style = move |element: web_sys::Element| {
                    element
                        .set_attribute(
                            "style",
                            "color: var(--green-700); text-decoration-line: underline;",
                        )
                        .unwrap_or_else(|_| {
                            web_sys::console::log_1(&"Failed to set side nav style".into());
                        });
                };

                let mut found = false;
                for (id, mobile_nav_id, desktop_nav_id) in &ids_rev {
                    if let Some(element) = document.get_element_by_id(mobile_nav_id) {
                        remove_style(element);
                    }
                    if let Some(element) = document.get_element_by_id(desktop_nav_id) {
                        remove_style(element);
                    }
                    if !found {
                        if let Some(element) = document.get_element_by_id(id) {
                            let rect = element.get_bounding_client_rect();
                            let element_y = rect.top();
                            if element_y - 96.0 * 3.0 <= 0.0 {
                                found = true;
                                if let Some(element) = document.get_element_by_id(mobile_nav_id) {
                                    add_style(element);
                                }
                                if let Some(element) = document.get_element_by_id(desktop_nav_id) {
                                    add_style(element);
                                }
                            }
                        }
                    }
                }
            }) as Box<dyn FnMut()>);

            // prevent closure from being dropped
            let closure_ref = closure.into_js_value();

            window
                .add_event_listener_with_callback("scroll", closure_ref.as_ref().unchecked_ref())
                .unwrap_or_else(|_| {
                    web_sys::console::log_1(&"Failed to set side nav scroll event handler".into());
                });

            closure_keeper.set(Some(closure_ref));
        });
    }

    use_drop(move || {
        let window = window().expect("Failed to get side nav window for event listener removal");
        window
            .remove_event_listener_with_callback(
                "scroll",
                closure_keeper
                    .write()
                    .take()
                    .unwrap()
                    .as_ref()
                    .unchecked_ref(),
            )
            .unwrap_or_else(|_| {
                web_sys::console::log_1(&"Failed to remove side nav scroll event handler".into());
            });
    });

    let expanded = use_signal(|| false);

    rsx! {
        div { class: "lg:hidden fixed top-24 left-4 p-2 z-20",
            MobileSideNavBurgerMenu { expanded }
            MobileSideNavDoormat { expanded, sections }
        }
    }
}

#[component]
fn MobileSideNavBurgerMenu(expanded: Signal<bool>) -> Element {
    rsx! {
        button {
            class: "size-12 text-xl flex-col items-center justify-center font-faSolid rounded-lg bg-gray-200 shadow-lg",
            onclick: move |_evt: MouseEvent| expanded.set(true),
            aria_expanded: "{expanded()}", // Accessibility
            span { "" }
        }
    }
}

#[component]
fn MobileSideNavDoormat(expanded: Signal<bool>, sections: Vec<SideNavSection>) -> Element {
    rsx! {
        div {
            class: "fixed top-20 inset-x-0 px-8 w-full bg-white flex-col items-center max-h-[calc(100dvh-5rem)] overflow-y-auto shadow-md",
            class: if expanded() { "flex" } else { "hidden" },

            div { class: "relative pb-8 pt-28 w-full max-w-7xl grid gap-y-8 grid-flow-row grid-cols-1",
                button {
                    class: "absolute -left-2 top-6 size-12 text-xl flex flex-col items-center justify-center font-faSolid rounded-lg bg-gray-200 shadow-lg",
                    onclick: move |_evt: MouseEvent| expanded.set(false),
                    span { "" }
                }
                span { class: "font-bold text-gray-700", "Contents" }
                SideNavSectionsView {
                    sections,
                    level: 0,
                    prefix: "mobile-side-nav-".to_string(),
                    expanded: Some(expanded),
                }
            }
        }
    }
}

#[component]
fn SideNavSectionsView(
    sections: Vec<SideNavSection>,
    level: u32,
    prefix: String,
    expanded: Option<Signal<bool>>,
) -> Element {
    let handler: NavigationHandler = use_context();

    let elements: Vec<Element> = sections
        .into_iter()
        .map(|SideNavSection { id,title,subsections}| {
            let handler = handler.clone();
            rsx! {
                li { class: "ml-[1em]",
                    div {
                        class: "cursor-pointer",
                        class: if level == 0 { "font-semibold text-gray-700" } else if level == 1 { "font-medium text-gray-600" } else { "text-gray-500" },
                        id: "{prefix}{id}",
                        onclick: move |_evt: MouseEvent| {
                            handler.call(id.clone());
                            if let Some(mut expanded) = expanded {
                                expanded.set(false);
                            }
                        },
                        "{title}"
                    }
                    if !subsections.is_empty() {
                        SideNavSectionsView {
                            sections: subsections,
                            level: level + 1,
                            prefix: prefix.clone(),
                        }
                    }
                }
            }
        }).collect();

    rsx! {
        ul { class: "list-none",
            for element in elements {
                {element}
            }
        }
    }
}

pub fn generate_side_nav(page: &WebPage) -> Vec<SideNavSection> {
    let mut sections: Vec<SideNavSection> = Vec::new();

    for element in &page.body.elements {
        if let BodyElement::Section { title, id } = element {
            sections.push(SideNavSection {
                id: id.clone(),
                title: title.to_string(),
                subsections: Vec::new(),
            });
        } else if let BodyElement::SubSection { title, id } = element {
            if let Some(section) = sections.last_mut() {
                section.subsections.push(SideNavSection {
                    id: id.clone(),
                    title: title.to_string(),
                    subsections: Vec::new(),
                });
            }
        } else if let BodyElement::SubSubSection { title, id } = element {
            if let Some(section) = sections.last_mut() {
                if let Some(subsection) = section.subsections.last_mut() {
                    subsection.subsections.push(SideNavSection {
                        id: id.clone(),
                        title: title.to_string(),
                        subsections: Vec::new(),
                    });
                }
            }
        }
    }

    if page.references.is_some() {
        sections.push(SideNavSection {
            id: "references".into(),
            title: "References".into(),
            subsections: Vec::new(),
        });
    }

    sections
}

#[derive(Debug, Clone, PartialEq)]
pub struct SideNavSection {
    pub id: String,
    pub title: String,
    pub subsections: Vec<SideNavSection>,
}

impl SideNavSection {
    fn collect_ids(&self) -> Vec<String> {
        let mut ids = vec![self.id.clone()];
        for subsection in &self.subsections {
            ids.extend(subsection.collect_ids());
        }
        ids
    }
}
