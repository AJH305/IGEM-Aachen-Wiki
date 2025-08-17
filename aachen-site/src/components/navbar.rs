use crate::components::basic::LogoHome;
use crate::Route;
use async_std::task::sleep;
use dioxus::prelude::*;
use std::string::ToString;
use std::time::Duration;

#[derive(Clone, PartialEq)]
struct NavbarPageEntry {
    title: String,
    subtitle: String,
    icon: char,
    to: NavigationTarget,
}

#[derive(Clone, PartialEq)]
struct NavbarPageSection {
    name: String,
    entries: Vec<NavbarPageEntry>,
}

#[derive(Clone, PartialEq)]
struct NavbarItem {
    name: String,
    sections: Vec<NavbarPageSection>,
}

pub fn Navbar() -> Element {
    let navbar_structure = create_navbar_structure();

    rsx! {
        nav {
            class: "fixed top-0 z-30 px-4 sm:px-8 w-full flex flex-col items-center bg-white shadow-md",
            id: "navbar",

            div { class: "w-full max-w-7xl flex flex-row items-center justify-between h-20",

                LogoHome {}

                MobileNavbar { items: navbar_structure.clone() }

                DesktopNavbar { items: navbar_structure }
            }
        }
        // take up space of navbar
        div { class: "h-20" }
    }
}

#[component]
fn MobileNavbar(items: Vec<NavbarItem>) -> Element {
    let expanded = use_signal(|| false);

    rsx! {
        div { class: "flex lg:hidden flex-row items-center",

            div { class: "mr-2 sm:mr-12", AchievementsLink {} }

            MobileNavbarBurgerMenu { expanded }

            MobileNavbarDoormat { expanded, items }
        }
    }
}

#[component]
fn MobileNavbarBurgerMenu(expanded: Signal<bool>) -> Element {
    rsx! {
        button {
            class: "size-10 flex flex-col items-center justify-center group",
            onclick: move |_evt: MouseEvent| expanded.toggle(),
            aria_expanded: "{expanded()}", // Accessibility
            div {
                class: "w-6 h-0.5 transition-all duration-300 bg-gray-700 group-hover:bg-black",
                class: if expanded() { "translate-y-2 -rotate-45" },
            }
            div {
                class: "h-0.5 bg-black my-1.5 transition-all duration-300 bg-gray-700 group-hover:bg-black",
                class: if expanded() { "w-0" } else { "w-6" },
            }
            div {
                class: "w-6 h-0.5 bg-black transition-all duration-300 bg-gray-700 group-hover:bg-black",
                class: if expanded() { "-translate-y-2 rotate-45" },
            }
        }
    }
}

#[component]
fn MobileNavbarDoormat(expanded: Signal<bool>, items: Vec<NavbarItem>) -> Element {
    rsx! {
        div {
            class: "absolute top-20 inset-x-0 px-8 w-full bg-white flex-col items-center max-h-[calc(100dvh-5rem)] overflow-y-auto shadow-md",
            class: if expanded() { "flex" } else { "hidden" },

            div { class: "py-8 w-full max-w-7xl grid gap-y-8 grid-flow-row grid-cols-1",

                for item in items {
                    MobileNavbarItemView { item }
                }

                HandbookLink {}
            }
        }
    }
}

#[component]
fn MobileNavbarItemView(item: NavbarItem) -> Element {
    let mut expanded = use_signal(|| false);

    rsx! {
        div {
            button {
                class: "flex flex-row gap-x-2 items-center text-gray-700 hover:text-black transition duration-300",
                onclick: move |_evt: MouseEvent| expanded.toggle(),
                aria_expanded: "{expanded()}", // Accessibility
                div { class: "font-semibold text-normal", "{item.name}" }
                div {
                    class: "font-faSolid font-semibold text-normal transition duration-300",
                    class: if expanded() { "rotate-180" },
                    ""
                }
            }
            div {
                class: "py-8 grid gap-6 gridgrid-rows-[1fr_1fr_1fr]",
                class: if !expanded() { "hidden" },
                for section in item.sections {
                    NavbarPageSectionView { section }
                }
            }
        }
    }
}

#[component]
fn DesktopNavbar(items: Vec<NavbarItem>) -> Element {
    let hovered = use_signal(|| [false; 4]);
    let extended = use_signal(|| [false; 4]);

    rsx! {
        div { class: "hidden lg:flex flex-row items-center",

            for (index , item) in items.into_iter().enumerate() {
                div {
                    DesktopNavbarItemView {
                        hovered,
                        extended,
                        index,
                        item,
                    }
                }
            }

            div { class: "ml-4", HandbookLink {} }

            div { class: "ml-8", AchievementsLink {} }
        }
    }
}

#[component]
fn DesktopNavbarItemView(
    hovered: Signal<[bool; 4]>,
    extended: Signal<[bool; 4]>,
    index: usize,
    item: NavbarItem,
) -> Element {
    rsx! {
        button {
            class: "px-4 flex flex-row gap-x-2 h-20 items-center text-gray-700 hover:text-black transition duration-300",
            onmouseenter: move |_evt: MouseEvent| {
                hovered.write()[index] = true;
                let mut extended = extended.write();
                if extended.iter().all(|item| !item) {
                    extended[index] = true;
                }
            },
            onmouseleave: move |_evt: MouseEvent| {
                hovered.write()[index] = false;
                if extended.read()[index] {
                    spawn(async move {
                        sleep(Duration::from_millis(200)).await;
                        let hovered = hovered.read();
                        let mut extended = extended.write();
                        if !hovered[index] {
                            extended[index] = false;
                            for i in 0..4 {
                                if hovered[i] {
                                    extended[i] = true;
                                }
                            }
                        }
                    });
                }
            },
            div { class: "font-semibold text-normal", "{item.name}" }
            div {
                class: "font-faSolid font-semibold text-normal transition duration-300",
                class: if extended.read()[index] { "rotate-180" },
                ""
            }
            DesktopNavbarDoormat { extended, index, sections: item.sections }
        }
    }
}

#[component]
fn DesktopNavbarDoormat(
    extended: Signal<[bool; 4]>,
    index: usize,
    sections: Vec<NavbarPageSection>,
) -> Element {
    rsx! {
        div {
            class: "absolute top-20 inset-x-0 px-8 w-full bg-white flex-col items-center shadow-md",
            class: if extended.read()[index] { "flex" } else { "hidden" },
            div { class: "py-8 w-full max-w-7xl grid gap-6 grid-rows-[1fr_1fr_1fr] grid-cols-1 lg:grid-rows-1 lg:grid-cols-[1fr_1fr_1fr]",
                for section in sections {
                    NavbarPageSectionView { section }
                }
            }
        }
    }
}

#[component]
fn NavbarPageSectionView(section: NavbarPageSection) -> Element {
    rsx! {
        div { class: "grid grid-rows-[max-content] gap-y-2",

            div { class: "text-sm font-semibold justify-self-start", "{section.name}" }

            for entry in section.entries {
                NavbarPageEntryView { entry }
            }
        }
    }
}

#[component]
fn NavbarPageEntryView(entry: NavbarPageEntry) -> Element {
    rsx! {
        Link {
            class: "grid grid-cols-[max-content_1fr] items-start p-3 gap-x-4 rounded-lg hover:bg-purple-600 hover:text-white transition duration-300",
            to: entry.to,
            div { class: "font-faSolid font-black text-white text-xl leading-[3rem] text-center bg-purple-900 size-12 rounded-full",
                "{entry.icon}"
            }
            div { class: "grid justify-items-start text-left",
                div { class: "text-normal font-semibold mb-0.5", "{entry.title}" }
                div { class: "text-sm", "{entry.subtitle}" }
            }
        }
    }
}

fn HandbookLink() -> Element {
    rsx! {
        Link {
            class: "flex gap-x-3 items-center justify-center px-6 py-3 rounded-lg bg-purple-900 hover:bg-purple-600 transition duration-300",
            to: Route::Handbook {
                url_fragment: String::new(),
           },
            div { class: "font-faSolid font-black text-white text-xl leading-5", "" }
            div { class: "font-semibold text-white leading-4", "Handbook" }
        }
    }
}

fn AchievementsLink() -> Element {
    rsx! {
        Link {
            class: "flex items-center justify-center transform hover:scale-110 transition-transform duration-300",
            to: Route::Team_Achievements {
                url_fragment: String::new(),
            },
            img {
                src: "https://static.igem.wiki/teams/5088/wiki/images/team/achievements/biobrick-overgrad.webp",
                class: "size-16 rounded-full",
            }
        }
    }
}

#[allow(clippy::too_many_lines)]
fn create_navbar_structure() -> Vec<NavbarItem> {
    vec![
        NavbarItem {
            name: "Project".into(),
            sections: vec![
                NavbarPageSection {
                    name: "Overview".into(),
                    entries: vec![
                        NavbarPageEntry {
                            title: "Project Description".into(),
                            subtitle: "Get to know Tarakate".into(),
                            icon: '',
                            to: Route::Description {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Rubber 101".into(),
                            subtitle: "Stretching Boundaries".into(),
                            icon: '',
                            to: Route::Rubber101 {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Glossary".into(),
                            subtitle: "Frequently used Terms".into(),
                            icon: '',
                            to: Route::Glossary {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                    ],
                },
                NavbarPageSection {
                    name: "Plant Engineering".into(),
                    entries: vec![
                        NavbarPageEntry {
                            title: "Contribution".into(),
                            subtitle: "For the Community".into(),
                            icon: '',
                            to: Route::Contribution {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Engineering".into(),
                            subtitle: "DBTL Cycles".into(),
                            icon: '',
                            to: Route::Engineering {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Plant Synthetic Biology".into(),
                            subtitle: "Growing New Possibilities".into(),
                            icon: '',
                            to: Route::Plant {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                    ],
                },
                NavbarPageSection {
                    name: "Implementation".into(),
                    entries: vec![
                        NavbarPageEntry {
                            title: "Sustainability".into(),
                            subtitle: "Sustainable Development".into(),
                            icon: '',
                            to: Route::Sustainability {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Agriculture".into(),
                            subtitle: "Importance of Industrial Crops".into(),
                            icon: '',
                            to: Route::Agriculture {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Climate Change & Biodiversity".into(),
                            subtitle: "Future Challenges".into(),
                            icon: '',
                            to: Route::ClimateChangeBiodiversity {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                    ],
                },
            ],
        },
        NavbarItem {
            name: "Lab".into(),
            sections: vec![
                NavbarPageSection {
                    name: "Wetlab".into(),
                    entries: vec![
                        NavbarPageEntry {
                            title: "Plant Transformation".into(),
                            subtitle: "Making Plants easier to Engineer".into(),
                            icon: '',
                            to: Route::PlantTransformation {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "non-AMT".into(),
                            subtitle: "Transformation beyond Agrobacterium".into(),
                            icon: '',
                            to: Route::NonAmt {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Experiments".into(),
                            subtitle: "Material & Methods".into(),
                            icon: '',
                            to: Route::Experiments {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                    ],
                },
                NavbarPageSection {
                    name: " ".into(),
                    entries: vec![
                        NavbarPageEntry {
                            title: "Part Collection".into(),
                            subtitle: "Our Dandelion Toolbox".into(),
                            icon: '',
                            to: Route::PartCollection {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Results".into(),
                            subtitle: "This Years Achievements".into(),
                            icon: '',
                            to: Route::Results {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Measurement".into(),
                            subtitle: "Characterizing Plant Parts".into(),
                            icon: '',
                            to: Route::Measurement {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                    ],
                },
                NavbarPageSection {
                    name: "Drylab".into(),
                    entries: vec![
                        NavbarPageEntry {
                            title: "Transcriptomics".into(),
                            subtitle: "In Silico Part Identification".into(),
                            icon: '',
                            to: Route::Transcriptomics {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Automation".into(),
                            subtitle: "Increasing Throughput".into(),
                            icon: '',
                            to: Route::Automation {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Geospatial Analysis".into(),
                            subtitle: "Past and Future of Natural Rubber".into(),
                            icon: '',
                            to: Route::Gis {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                    ],
                },
            ],
        },
        NavbarItem {
            name: "Engagement".into(),
            sections: vec![
                NavbarPageSection {
                    name: "Human Practices".into(),
                    entries: vec![
                        NavbarPageEntry {
                            title: "Human Practices".into(),
                            subtitle: "Overview of our HP efforts".into(),
                            icon: '',
                            to: Route::HumanPractices {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Dandelion in Recent History".into(),
                            subtitle: "History of Rubber Production".into(),
                            icon: '',
                            to: Route::HumanPractices_History {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Social Consequences".into(),
                            subtitle: "Affected Stakeholders".into(),
                            icon: '',
                            to: Route::HumanPractices_Social {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Challenges".into(),
                            subtitle: "Engineering Dandelion".into(),
                            icon: '',
                            to: Route::HumanPractices_Challenges {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                    ],
                },
                NavbarPageSection {
                    name: " ".into(),
                    entries: vec![
                        NavbarPageEntry {
                            title: "Implementation".into(),
                            subtitle: "Bringing it to the Field".into(),
                            icon: '',
                            to: Route::HumanPractices_Implementation {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Legal & Political Framework".into(),
                            subtitle: "Exploring the Interdependence".into(),
                            icon: '',
                            to: Route::HumanPractices_LegalPolitical {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Economic Stakeholders".into(),
                            subtitle: "What Drives the Industry?".into(),
                            icon: '',
                            to: Route::HumanPractices_EconomicStakeholders {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Safety & Security".into(),
                            subtitle: "Taking Precautions".into(),
                            icon: '',
                            to: Route::HumanPractices_SafetySecurity {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                    ],
                },
                NavbarPageSection {
                    name: "Public Engagement".into(),
                    entries: vec![
                        NavbarPageEntry {
                            title: "Women in Science".into(),
                            subtitle: "Dissecting the Status Quo".into(),
                            icon: '',
                            to: Route::PublicEngagement_WomenInScience {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Girls' Day".into(),
                            subtitle: "Inspiring Future Generations".into(),
                            icon: '',
                            to: Route::PublicEngagement_GirlsDay {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Science Slam".into(),
                            subtitle: "Celebrating Diversity".into(),
                            icon: '',
                            to: Route::PublicEngagement_ScienceSlam {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Exhibition".into(),
                            subtitle: "Our Project in the Public Eye".into(),
                            icon: '',
                            to: Route::PublicEngagement_ExhibitionSchreiber {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                    ],
                },
            ],
        },
        NavbarItem {
            name: "Team".into(),
            sections: vec![
                NavbarPageSection {
                    name: "Meet the Team".into(),
                    entries: vec![
                        NavbarPageEntry {
                            title: "Team Members".into(),
                            subtitle: "Get to know our Team".into(),
                            icon: '',
                            to: Route::Team {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Attributions".into(),
                            subtitle: "Who did What?".into(),
                            icon: '',
                            to: Route::Attributions {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                    ],
                },
                NavbarPageSection {
                    name: "External Support".into(),
                    entries: vec![
                        NavbarPageEntry {
                            title: "Sponsors".into(),
                            subtitle: "Backing our Vision".into(),
                            icon: '',
                            to: Route::Team_Sponsors {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Special Thanks".into(),
                            subtitle: "People that deserve Special Thanks".into(),
                            icon: '',
                            to: Route::Team_SpecialThanks {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                    ],
                },
                NavbarPageSection {
                    name: "Not so serious Stuff".into(),
                    entries: vec![
                        NavbarPageEntry {
                            title: "Season Gallery".into(),
                            subtitle: "Random Shenanigans".into(),
                            icon: '',
                            to: Route::Team_SeasonGallery {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                        NavbarPageEntry {
                            title: "Tarakate Cooking Book".into(),
                            subtitle: "Culinary Masterpieces".into(),
                            icon: '',
                            to: Route::Team_Recipes {
                                url_fragment: String::new(),
                            }
                            .into(),
                        },
                    ],
                },
            ],
        },
    ]
}
