#![allow(non_snake_case)]

mod components;
mod handmade_pages;

use crate::components::ast::webpage::WebPageView;
use crate::handmade_pages::attributions::Attributions;
use crate::handmade_pages::home::Home;
use crate::handmade_pages::not_found::NotFound;
use aachen_ast::*;
use aachen_generation::generate_context;
use aachen_generation::generate_pages;
use dioxus::prelude::*;
use std::panic;
use std::rc::Rc;

#[derive(Clone)]
pub struct NavigationHandler(Rc<dyn Fn(String)>);

impl NavigationHandler {
    pub fn call(&self, new_fragment: String) {
        self.0(new_fragment);
    }
}

#[derive(Clone)]
pub struct ImageOverlayHandler(Signal<String>);

impl ImageOverlayHandler {
    pub fn open(&mut self, url: String) {
        self.0.set(url);
    }
}

generate_pages!(
    "./aachen-site/pages/",
    [
        ("Home", "/"),
        ("Attributions", "/attributions")
    ],
    [
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
    ]
);

fn main() {
    panic::set_hook(Box::new(console_error_panic_hook::hook));
    print!("control");
    launch(App);
}

fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: asset!("./assets/tailwind.css") }
        document::Script { src: asset!("./assets/iframe-resize.js") }
        document::Script { src: asset!("./assets/plotly.min.js") }
        Router::<Route> {}
    }
}
