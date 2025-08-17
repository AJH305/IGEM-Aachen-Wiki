use dioxus::prelude::*;
use aachen_generation::generate_pages;
use rstest::rstest;

#[rstest]
fn test_macro_expansion() {
    #[component]
    fn Home(url_fragment: ReadOnlySignal<String>) -> Element {
        rsx! {}
    }
    #[component]
    fn Attributions(url_fragment: ReadOnlySignal<String>) -> Element {
        rsx! {}
    }
    #[component]
    fn ProjectDescription(url_fragment: ReadOnlySignal<String>) -> Element {
        rsx! {}
    }
    #[component]
    fn Contribution(url_fragment: ReadOnlySignal<String>) -> Element {
        rsx! {}
    }
    #[component]
    fn EngineeringSuccess(url_fragment: ReadOnlySignal<String>) -> Element {
        rsx! {}
    }
    #[component]
    fn HumanPractices(url_fragment: ReadOnlySignal<String>) -> Element {
        rsx! {}
    }
    #[component]
    fn Plant(url_fragment: ReadOnlySignal<String>) -> Element {
        rsx! {}
    }

    generate_pages!(
        "./tests/complex",
        [
            ("Home", "/"),
            ("Attributions", "/attributions"),
            ("ProjectDescription", "/description"),
            ("Contribution", "/contribution"),
            ("EngineeringSuccess", "/engineering"),
            ("HumanPractices", "/human-practices"),
            ("Plant", "/plant"),
        ],
        []
    );

    let home_route = Route::Home {
        url_fragment: String::new(),
    };
    assert_eq!(format!("{home_route:?}"), "Home { url_fragment: \"\" }");
}
