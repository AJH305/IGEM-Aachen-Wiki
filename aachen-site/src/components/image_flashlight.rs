use dioxus::prelude::*;
use dioxus::web::WebEventExt;
use web_sys::wasm_bindgen::JsCast;

#[component]
pub fn ImageFlashlight(before_url: String, after_url: String) -> Element {
    let mut container: Signal<Option<web_sys::HtmlElement>> = use_signal(|| None);
    let mut before_image: Signal<Option<web_sys::HtmlElement>> = use_signal(|| None);

    let update_mask = move |position_x: f64, position_y: f64| {
        let container_rect = container().unwrap().get_bounding_client_rect();
        let x = position_x - container_rect.left();
        let y = position_y - container_rect.top();

        // the flashlight is 8% the size of the container width
        let size = container_rect.width() * 0.05;

        let edge_size = size * 1.5;

        let before_style = before_image().unwrap().style();
        let mask = format!("radial-gradient(circle at {x}px {y}px, transparent {size}px, rgba(0, 0, 0, 0.8) {}px, black {}px)", size + edge_size, size + edge_size + 1.0);
        before_style
            .set_property("mask-image", &mask)
            .unwrap_or_else(|_| {
                web_sys::console::log_1(&"Failed to set image flashlight mask".into());
            });
        before_style
            .set_property("-webkit-mask-image", &mask)
            .unwrap_or_else(|_| {
                web_sys::console::log_1(&"Failed to set image flashlight mask".into());
            });
    };

    let remove_mask = move || {
        let before_style = before_image().unwrap().style();
        before_style
            .remove_property("mask-image")
            .unwrap_or_else(|_| {
                web_sys::console::log_1(&"Failed to remove image flashlight mask".into());
                String::new()
            });
        before_style
            .remove_property("-webkit-mask-image")
            .unwrap_or_else(|_| {
                web_sys::console::log_1(&"Failed to remove image flashlight mask".into());
                String::new()
            });
    };

    rsx! {
        div {
            class: "w-full h-full object-cover relative overflow-hidden",
            onmounted: move |evt: MountedEvent| async move {
                container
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
            onmousemove: move |evt: MouseEvent| {
                update_mask(evt.client_coordinates().x, evt.client_coordinates().y);
                evt.prevent_default();
            },
            onmouseleave: move |evt: MouseEvent| {
                remove_mask();
                evt.prevent_default();
            },
            img {
                class: "absolute top-0 left-0 w-full h-full object-cover",
                src: "{after_url}",
            }
            img {
                class: "absolute top-0 left-0 w-full h-full object-cover z-10 pointer-events-none",
                src: "{before_url}",
                onmounted: move |evt: MountedEvent| async move {
                    before_image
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
            }
        }
    }
}
