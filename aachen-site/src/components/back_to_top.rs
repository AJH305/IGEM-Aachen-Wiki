use dioxus::prelude::*;
use dioxus::web::WebEventExt;
use web_sys::wasm_bindgen::closure::Closure;
use web_sys::wasm_bindgen::JsCast;
use web_sys::{window, ScrollToOptions};

pub fn BackToTop() -> Element {
    let mut closure_keeper = use_signal(|| None);

    let mut back_to_top_element: Signal<Option<web_sys::HtmlElement>> = use_signal(|| None);

    use_effect(move || {
        let window = window().expect("Failed to get back to top window");
        let window_clone = window.clone();
        let document = window
            .document()
            .expect("Failed to get back to top document");
        let body = document.body().expect("Failed to get back to top body");

        let closure = Closure::wrap(Box::new(move || {
            let client_height = body.client_height();
            let scroll_height = window
                .inner_height()
                .expect("Failed to get back to top scroll height")
                .as_f64()
                .expect("Failed to parse back to top scroll height");
            let height = f64::from(client_height) - scroll_height;
            let scroll_y = window
                .scroll_y()
                .expect("Failed to get back to top scroll y");
            let progress = scroll_y / height;

            let opacity = if scroll_y >= scroll_height {
                1.0
            } else {
                scroll_y / scroll_height
            };

            let border_fill_angle = progress * 360.0;

            let back_to_top_element_style = back_to_top_element().unwrap().style();
            let background = format!("conic-gradient(var(--green-700) {border_fill_angle}deg, var(--green-500) {border_fill_angle}deg 360deg)");
            back_to_top_element_style
                .set_property("opacity", &opacity.to_string())
                .unwrap_or_else(|_| {
                    web_sys::console::log_1(&"Failed to set back to top opacity".into());
                });
            back_to_top_element_style
                .set_property("background", &background)
                .unwrap_or_else(|_| {
                    web_sys::console::log_1(&"Failed to set back to top background".into());
                });
        }) as Box<dyn FnMut()>);

        // prevent closure from being dropped
        let closure_ref = closure.into_js_value();

        window_clone
            .add_event_listener_with_callback("scroll", closure_ref.as_ref().unchecked_ref())
            .unwrap_or_else(|_| {
                web_sys::console::log_1(&"Failed to set back to top scroll event handler".into());
            });

        closure_keeper.set(Some(closure_ref));
    });

    use_drop(move || {
        let window = window().expect("Failed to get back to top window for event listener removal");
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
                web_sys::console::log_1(
                    &"Failed to remove back to top scroll event handler".into(),
                );
            });
    });

    rsx! {
        button {
            class: "fixed bottom-4 right-4 p-2 z-40 flex items-center justify-center rounded-full",
            onmounted: move |evt: MountedEvent| async move {
                back_to_top_element
                    .set(
                        Some(
                            evt
                                .data()
                                .as_web_event()
                                .dyn_ref::<web_sys::HtmlElement>()
                                .unwrap()
                                .clone(),
                        ),
                    );
            },
            onclick: move |_evt: MouseEvent| scroll_back_up(),
            style: "opacity: 0; background: conic-gradient(var(--green-700) 0deg, var(--green-500) 0deg 360deg);",

            span { class: "font-faSolid w-12 h-12 text-[2rem] text-green-700 rounded-full bg-white",
                ""
            }
        }
    }
}

fn scroll_back_up() {
    let window = window().expect("Failed to get back to top window for scrolling");

    let options = ScrollToOptions::new();
    options.set_behavior(web_sys::ScrollBehavior::Smooth);
    options.set_top(0.0);

    window.scroll_with_scroll_to_options(&options);
}
