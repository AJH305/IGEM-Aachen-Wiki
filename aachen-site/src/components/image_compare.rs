use dioxus::prelude::*;
use dioxus::web::WebEventExt;
use web_sys::wasm_bindgen::closure::Closure;
use web_sys::wasm_bindgen::JsCast;
use web_sys::window;

#[component]
pub fn ImageCompare(before_url: String, after_url: String) -> Element {
    let mut mouse_move_closure_keeper = use_signal(|| None);
    let mut mouse_up_closure_keeper = use_signal(|| None);
    let mut touch_move_closure_keeper = use_signal(|| None);
    let mut touch_end_closure_keeper = use_signal(|| None);

    let mut container: Signal<Option<web_sys::HtmlElement>> = use_signal(|| None);
    let mut before_image: Signal<Option<web_sys::HtmlElement>> = use_signal(|| None);
    let mut slider: Signal<Option<web_sys::HtmlElement>> = use_signal(|| None);

    let mut is_dragging = use_signal(|| false);
    let mut slider_pos = use_signal(|| 0.5);

    let mut update_mask = move |position_x: Option<f64>| {
        let container_rect = container().unwrap().get_bounding_client_rect();
        let container_width = container_rect.width();

        if let Some(position_x) = position_x {
            let x = (position_x - container_rect.left())
                .min(container_width)
                .max(0.0);
            slider_pos.set(x / container_width);
        }

        let x = slider_pos() * container_width;

        // update mask
        let before_style = before_image().unwrap().style();
        let mask_image = format!("linear-gradient(to right, black {x}px, transparent {x}px)");
        before_style
            .set_property("mask-image", &mask_image)
            .unwrap_or_else(|_| {
                web_sys::console::log_1(&"Failed to set image compare mask".into());
            });
        before_style
            .set_property("-webkit-mask-image", &mask_image)
            .unwrap_or_else(|_| {
                web_sys::console::log_1(&"Failed to set image compare mask".into());
            });

        // update slider position
        let slider_left = x - (f64::from(slider().unwrap().client_width()) / 2.0);
        slider()
            .unwrap()
            .style()
            .set_property("left", &format!("{slider_left}px"))
            .unwrap_or_else(|_| {
                web_sys::console::log_1(&"Failed to set image compare slider position".into());
            });
    };

    // onload
    use_effect(move || update_mask(None));

    use_effect(move || {
        let window = window().expect("Failed to get image compare window for event registration");

        // mouse move
        let closure = Closure::wrap(Box::new(move |evt: web_sys::MouseEvent| {
            if is_dragging() {
                update_mask(Some(f64::from(evt.client_x())));
            }
        }) as Box<dyn FnMut(_)>);
        // prevent closure from being dropped
        let closure_ref = closure.into_js_value();
        window
            .add_event_listener_with_callback("mousemove", closure_ref.as_ref().unchecked_ref())
            .unwrap_or_else(|_| {
                web_sys::console::log_1(
                    &"Failed to set image compare mousemove event handler".into(),
                );
            });
        mouse_move_closure_keeper.set(Some(closure_ref));

        // mouse up
        let closure = Closure::wrap(Box::new(move |_evt: web_sys::MouseEvent| {
            is_dragging.set(false);
        }) as Box<dyn FnMut(_)>);
        // prevent closure from being dropped
        let closure_ref = closure.into_js_value();
        window
            .add_event_listener_with_callback("mouseup", closure_ref.as_ref().unchecked_ref())
            .unwrap_or_else(|_| {
                web_sys::console::log_1(
                    &"Failed to set image compare mouseup event handler".into(),
                );
            });
        mouse_up_closure_keeper.set(Some(closure_ref));

        // touch move
        let closure = Closure::wrap(Box::new(move |evt: web_sys::TouchEvent| {
            if is_dragging() {
                let touches = evt.touches();
                if touches.length() > 0 {
                    if let Some(touch) = touches.item(0) {
                        update_mask(Some(f64::from(touch.client_x())));
                    } else {
                        web_sys::console::log_1(
                            &"Failed to get image compare touchmove data".into(),
                        );
                    }
                }
            }
        }) as Box<dyn FnMut(_)>);
        // prevent closure from being dropped
        let closure_ref = closure.into_js_value();
        window
            .add_event_listener_with_callback("touchmove", closure_ref.as_ref().unchecked_ref())
            .unwrap_or_else(|_| {
                web_sys::console::log_1(
                    &"Failed to set image compare touchmove event handler".into(),
                );
            });
        touch_move_closure_keeper.set(Some(closure_ref));

        // touch end
        let closure = Closure::wrap(Box::new(move |_evt: web_sys::TouchEvent| {
            is_dragging.set(false);
        }) as Box<dyn FnMut(_)>);
        // prevent closure from being dropped
        let closure_ref = closure.into_js_value();
        window
            .add_event_listener_with_callback("touchend", closure_ref.as_ref().unchecked_ref())
            .unwrap_or_else(|_| {
                web_sys::console::log_1(
                    &"Failed to set image compare touchend event handler".into(),
                );
            });
        touch_end_closure_keeper.set(Some(closure_ref));
    });

    use_drop(move || {
        let window =
            window().expect("Failed to get image compare window for event listener removal");

        // mouse move
        window
            .remove_event_listener_with_callback(
                "mousemove",
                mouse_move_closure_keeper
                    .write()
                    .take()
                    .unwrap()
                    .as_ref()
                    .unchecked_ref(),
            )
            .unwrap_or_else(|_| {
                web_sys::console::log_1(
                    &"Failed to remove image compare mousemove event handler".into(),
                );
            });

        // mouse up
        window
            .remove_event_listener_with_callback(
                "mouseup",
                mouse_up_closure_keeper
                    .write()
                    .take()
                    .unwrap()
                    .as_ref()
                    .unchecked_ref(),
            )
            .unwrap_or_else(|_| {
                web_sys::console::log_1(
                    &"Failed to remove image compare mouseup event handler".into(),
                );
            });

        // touch move
        window
            .remove_event_listener_with_callback(
                "touchmove",
                touch_move_closure_keeper
                    .write()
                    .take()
                    .unwrap()
                    .as_ref()
                    .unchecked_ref(),
            )
            .unwrap_or_else(|_| {
                web_sys::console::log_1(
                    &"Failed to remove image compare touchmove event handler".into(),
                );
            });

        // touch end
        window
            .remove_event_listener_with_callback(
                "touchend",
                touch_end_closure_keeper
                    .write()
                    .take()
                    .unwrap()
                    .as_ref()
                    .unchecked_ref(),
            )
            .unwrap_or_else(|_| {
                web_sys::console::log_1(
                    &"Failed to remove image compare touchend event handler".into(),
                );
            });
    });

    rsx! {
        div {
            class: "w-full relative overflow-hidden",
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
            onresize: move |_evt: ResizeEvent| update_mask(None),
            img { class: "object-cover block w-full h-auto", src: "{after_url}" }
            img {
                class: "object-cover block w-full h-auto absolute top-0 left-0 z-10",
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
            div {
                class: "absolute top-1/2 transform -translate-y-1/2 z-20 select-none cursor-ew-resize text-white text-2xl font-faSolid flex items-center justify-center bg-black bg-opacity-75 rounded-full size-16",
                onmounted: move |evt: MountedEvent| async move {
                    slider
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
                onmousedown: move |evt: MouseEvent| {
                    is_dragging.set(true);
                    evt.prevent_default();
                },
                ontouchstart: move |evt: TouchEvent| {
                    is_dragging.set(true);
                    evt.prevent_default();
                },
                ""
            }
        }
    }
}
