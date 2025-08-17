use crate::components::ast::header::HeaderView;
use crate::components::back_to_top::BackToTop;
use crate::components::basic::{ContentWrapper, MainContent};
use crate::components::footer::Footer;
use crate::components::navbar::Navbar;
use dioxus::prelude::*;
use aachen_ast::Header;
use aachen_generation::generate_context;

#[component]
pub fn Attributions(url_fragment: ReadOnlySignal<String>) -> Element {
    generate_context!("Attributions");

    rsx! {
        Navbar {}
        BackToTop {}

        HeaderView {
            header: Header {
                title: "Attributions".into(),
                subtitle: Some("Who did what?".into()),
                image: Some(
                    "https://static.igem.wiki/teams/5088/wiki/images/attributions/attributions.webp"
                        .into(),
                ),
                parents: vec![("Home".into(), "/".into()), ("Team".into(), "/team".into())],
            },
        }

        MainContent {
            left: rsx! { "" },
            right: rsx! {
                ContentWrapper {
                    iframe {
                        class: "w-full",
                        id: "igem-attribution-form",
                        frame_border: 0,
                        scrolling: "no",
                        src: "https://teams.igem.org/wiki/5088/attributions",
                    }
                }
            },
        }

        Footer {}
    }
}
