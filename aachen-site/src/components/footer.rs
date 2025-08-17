use crate::components::basic::{ExternalLink, InternalLink, LogoHome};
use crate::Route;
use dioxus::prelude::*;
use aachen_ast::Url;

pub fn Footer() -> Element {
    rsx! {
        footer { class: "mt-16 px-8 w-full flex flex-col items-center shadow-[0_-4px_6px_-1px_rgb(0_0_0_/_0.1),_0_-2px_4px_-2px_rgb(0_0_0_/_0.1)]",

            div { class: "py-16 w-full max-w-7xl flex flex-col gap-y-8 items-center",

                LogoHome {}

                FooterQuickNav {}

                FooterSocials {}

                FooterText {}
            }
        }
    }
}

fn FooterQuickNav() -> Element {
    rsx! {
        div { class: "grid grid-cols-[0.25fr] justify-center",
            div { class: "grid grid-flow-row gap-y-2 gap-x-4 items-center grid-cols-[1fr_1fr_1fr] md:grid-flow-col",

                FooterLink {
                    to: Route::Description {
                        url_fragment: String::new(),
                    },
                    "Project Description"
                }

                FooterLink {
                    to: Route::Plant {
                        url_fragment: String::new(),
                    },
                    "Plant SynBio"
                }

                FooterLink {
                    to: Route::HumanPractices {
                        url_fragment: String::new(),
                    },
                    "Human Practices"
                }

                FooterLink {
                    to: Route::PartCollection {
                        url_fragment: String::new(),
                    },
                    "Part Collection"
                }

                FooterLink {
                    to: Route::Team_Sponsors {
                        url_fragment: String::new(),
                    },
                    "Sponsors"
                }

                FooterLink {
                    to: Route::Handbook {
                        url_fragment: String::new(),
                    },
                    "Handbook"
                }
            }
        }
    }
}

fn FooterSocials() -> Element {
    rsx! {
        div { class: "grid grid-flow-col grid-cols-max gap-x-6",

            // Instagram
            FooterSocialLink {
                class: "font-faBrands",
                url: "https://www.instagram.com/igemaachen/",
                ""
            }

            // LinkedIn
            FooterSocialLink {
                class: "font-faBrands",
                url: "https://www.linkedin.com/company/igem-team-aachen/",
                ""
            }

            // Mail
            FooterSocialLink {
                class: "font-faRegular",
                url: "mailto:igem2025@staff.uni-aachen.de",
                ""
            }

            // TikTok
            FooterSocialLink {
                class: "font-faBrands",
                url: "https://www.tiktok.com/@igem.aachen",
                ""
            }

            // X
            FooterSocialLink { class: "font-faBrands", url: "https://x.com/igemaachen", "" }
        }
    }
}

fn FooterText() -> Element {
    rsx! {
        div { class: "border-t pt-8 mt-12",
            "© 2025 - Content created by the iGEM Team Aachen 2025 is licensed under a "
            ExternalLink { url: "https://creativecommons.org/licenses/by/4.0/",
                "Creative Commons Attribution 4.0 International license"
            }
            "."
            br {}
            "See "
            InternalLink {
                to: Route::CreditsLicenses {
                    url_fragment: String::new(),
                },
                "Credits & Licenses"
            }
            " for more information."
            br {}
            "The repository used to create this website is available at "
            ExternalLink { url: "https://gitlab.igem.org/2025/aachen", "gitlab.igem.org/2025/aachen" }
            "."
            br {}
            "To make working on the wiki as accessible as possible, most pages are generated from plain text files."
            br {}
            "To learn more about this process, see "
            InternalLink {
                to: Route::HowToWiki {
                    url_fragment: String::new(),
                },
                "How To Wiki"
            }
            "."
        }
    }
}

#[component]
fn FooterLink(#[props(into)] to: NavigationTarget, children: Element) -> Element {
    rsx! {
        Link {
            class: "p-2 text-center font-semibold text-base text-gray-700 hover:text-black transition duration-300",
            to,
            {children}
        }
    }
}

#[component]
fn FooterSocialLink(class: Option<String>, #[props(into)] url: Url, children: Element) -> Element {
    let mut all_classes = "size-7 text-[1.75rem] leading-[1.75rem] font-bold text-gray-700 hover:text-black transition duration-300 ".to_string();
    if let Some(extra_classes) = class {
        all_classes.push_str(&extra_classes);
    }
    rsx! {
        a {
            class: all_classes,
            href: url,
            target: "_blank",
            rel: "noopener noreferrer",
            {children}
        }
    }
}
