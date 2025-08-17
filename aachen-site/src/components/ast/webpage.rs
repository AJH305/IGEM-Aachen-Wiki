use crate::components::ast::body::BodyView;
use crate::components::ast::header::HeaderView;
use crate::components::ast::references::ReferencesDetailsView;
use crate::components::back_to_top::BackToTop;
use crate::components::basic::MainContent;
use crate::components::footer::Footer;
use crate::components::navbar::Navbar;
use crate::components::side_nav::{generate_side_nav, DesktopSideNavView, MobileSideNavView};
use dioxus::prelude::*;
use aachen_ast::WebPage;

#[component]
pub fn WebPageView(page: WebPage) -> Element {
    let sections = generate_side_nav(&page);

    rsx! {
        Navbar {}
        BackToTop {}

        HeaderView { header: page.header }

        MainContent {
            left: rsx! {
                if !sections.is_empty() {
                    DesktopSideNavView { sections: sections.clone() }
                }
            },
            right: rsx! {
                BodyView { body: page.body }
                if let Some(references) = page.references {
                    ReferencesDetailsView { references }
                }
            },
        }

        if !sections.is_empty() {
            MobileSideNavView { sections }
        }

        Footer {}
    }
}
