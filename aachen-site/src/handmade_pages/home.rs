use crate::components::ast::block_block::BlockView;
use crate::components::ast::formatted_text::FormattedTextView;
use crate::components::ast::graphical::GraphicView;
use crate::components::back_to_top::BackToTop;
use crate::components::basic::{Bold, InternalLink};
use crate::components::footer::Footer;
use crate::components::image_compare::ImageCompare;
use crate::components::image_flashlight::ImageFlashlight;
use crate::components::navbar::Navbar;
use crate::Route;
use dioxus::prelude::*;
use aachen_ast::FormattedText;
use aachen_ast::{Block, FormattedTextElement, Graphic};
use aachen_generation::generate_context;

// Hinweis
// Das vorherige Hero() enthielt <head>, <body> und <script> Blöcke.
// Das ist in Dioxus Komponenten nicht erlaubt. Ich habe das Hero in
// valide RSX umgebaut und Mountpoints für Globe.gl vorgesehen.
// Die JS Einbindung muss in index.html erfolgen.
// Unten im Kommentar steht ein Beispiel für die index.html Einbindung
// und ein init Script, das Globe.gl lädt und initialisiert.

#[component]
pub fn Home(url_fragment: ReadOnlySignal<String>) -> Element {
    generate_context!("Home");

    rsx! {
        document::Title { "Aachen - iGEM 2025" }

        Navbar {}
        // BackToTop {}
        Hero {}

        // Facts {}
        // Deforestation {}
        // Alternative {}
        // Missing {}
        // Transcriptomics {}
        // Protocols {}
        // TwoSpecies {}
        // Gis {}
        // Handbook {}
        // Video {}

        Footer {}
    }
}

fn Hero() -> Element {
    // Alles in Dioxus RSX und Tailwind Klassen. Keine <head> oder <script> Tags hier.
    rsx! {
        // oberer Titelbereich
        div { class: "bg-white w-full h-[calc(100svh-5rem)] flex items-center justify-center text-center",
            div { class: "text-4xl font-bold font-sans", "iGEM Aachen 2025" }
        }

        // Floating Text links
        div {
            id: "floatingText",
            class: "pointer-events-none select-none fixed top-1/2 left-[10%] -translate-y-1/2 text-white text-[clamp(32px,6vw,80px)] leading-snug max-w-[500px] drop-shadow-xl z-[5]",
            p { b { "The nitrate pollution is a global problem" } }
        }

        
        
    }
}

fn Facts() -> Element {
    rsx! {
        div { class: "w-full bg-black text-white",
            HomeSlide {
                HomeSplitView {
                    image_left: true,
                    left: rsx! {
                        div { class: "text-2xl",
                            div { "50,000 products" }
                            div { "14,600,000 metric tons" }
                            div { "46,000,000,000$ global market" }
                        }
                    },
                    right: rsx! {
                        HomeText {
                            title: "The Importance of Rubber".to_string(),
                            body: rsx! {
                                "Rubber is a fundamental material in modern society, integral to industries ranging from "
                                Bold { "transportation" }
                                " and "
                                Bold { "healthcare" }
                                " to manufacturing and "
                                Bold { "consumer goods" }
                                ". Its unique properties, such as elasticity, resilience, and durability render it "
                                Bold { "indispensable" }
                                " across a myriad of applications."
                            },
                            link_to: Route::Rubber101 { url_fragment: String::new() },
                            link_text: "Explore the Background on Rubber".to_string(),
                        }
                    },
                }
            }
        }
    }
}

fn Deforestation() -> Element {
    rsx! {
        div { class: "w-full bg-black text-white pb-32",
            HomeSlide {
                HomeBigTitle { title: "However, there are alarming drawbacks to current methods of rubber cultivation.".to_string() }
                HomeImageWrapper { class: Some("w-full max-w-7xl my-8 flex flex-col items-center".to_string()),
                    ImageCompare { before_url: "https://static.igem.wiki/teams/5088/wiki/images/home/1993-v2.webp", after_url: "https://static.igem.wiki/teams/5088/wiki/images/home/2022-v2.webp" }
                }
                div { class: "w-full max-w-3xl font-semibold text-xl text-center pt-8",
                    "Since 1993, over "
                    Bold { "4 million hectares of tropical rainforest have been cleared" }
                    " to make way for rubber cultivation, and around 1 million hectares of rubber plantations are now located in Key Biodiversity Areas"
                }
            }
        }
    }
}

fn Alternative() -> Element {
    rsx! {
        HomeSlide {
            HomeSplitView {
                image_left: false,
                left: rsx! {
                    HomeText {
                        title: "But there is an alternative:".to_string(),
                        body: rsx! { "Dandelions have emerged as a promising alternative due to their natural rubber-producing abilities. Unlike rubber trees that require 7 to 10 years to yield a harvest, dandelions grow annually, making them adaptable to shifting demand. Furthermore, they can be cultivated in temperate climates and are highly resilient to diverse soils and environments." },
                        link_to: Route::Description { url_fragment: String::new() },
                        link_text: "Dive deeper into the details of our project".to_string(),
                    }
                },
                right: rsx! {
                    div { class: "relative w-full aspect-square max-w-xl",
                        HomeImageWrapper { class: Some("absolute top-0 right-0 w-[70%]".to_string()),
                            img { src: "https://static.igem.wiki/teams/5088/wiki/images/home/dandelion-v2.webp", class: "w-full" }
                        }
                        HomeImageWrapper { class: Some("absolute bottom-0 left-0 w-[70%]".to_string()),
                            img { src: "https://static.igem.wiki/teams/5088/wiki/images/home/root-v2.webp", class: "w-full" }
                        }
                    }
                },
            }
        }
    }
}

fn Missing() -> Element {
    rsx! {
        HomeSlide {
            HomeSplitView {
                image_left: true,
                left: rsx! {
                    div { class: "relative w-full aspect-square max-w-xl",
                        HomeImageWrapper { class: Some("absolute top-0 left-0 w-[60%]".to_string()),
                            img { src: "https://static.igem.wiki/teams/5088/wiki/images/home/pruefer-v2.webp", class: "w-full" }
                        }
                        HomeImageWrapper { class: Some("absolute bottom-0 right-0 w-[80%]".to_string()),
                            img { src: "https://static.igem.wiki/teams/5088/wiki/images/home/eickmeyer-v2.webp", class: "w-full" }
                        }
                    }
                },
                right: rsx! {
                    HomeText {
                        title: "What is missing?".to_string(),
                        body: rsx! {
                            "We spoke with 27 key stakeholders from diverse backgrounds to gain a comprehensive understanding of the historical context, social impact, and practical implementation of our project. In particular, we learned that the "
                            Bold { "primary limitation" }
                            " of dandelion "
                            Bold { "is not rubber yield" }
                            ", but rather other agriculturally significant traits that are essential for overcoming current challenges in cultivation and harvesting. But the tools necessary to engineer these complex traits are still missing."
                        },
                        link_to: Route::HumanPractices { url_fragment: String::new() },
                        link_text: "Discover our Integrated Human Practices efforts".to_string(),
                    }
                },
            }
        }
    }
}

fn Transcriptomics() -> Element {
    rsx! {
        HomeSlide {
            HomeSplitView {
                image_left: false,
                left: rsx! {
                    HomeText {
                        title: "Creating the Dandelion Part Collection".to_string(),
                        body: rsx! {
                            "To identify suitable regulatory parts for dandelion, we developed a "
                            InternalLink {
                                to: Route::Transcriptomics { url_fragment: String::new() },
                                FormattedTextView { text: "computational pipeline".into() }
                            }
                            " designed to identify regulatory elements with stable and consistent expression patterns. We designed, build and tested "
                            Bold { "over 30 novel" }
                            " regulatory parts via a ratiometric measurement  approach for effective and quantitative characterization."
                        },
                        link_to: Route::PartCollection { url_fragment: String::new() },
                        link_text: "Learn about our Dandelion Part Collection".to_string(),
                    }
                },
                right: rsx! {
                    HomeImageWrapper { class: Some("w-full max-w-xl".to_string()),
                        img { src: "https://static.igem.wiki/teams/5088/wiki/images/home/transcriptomics-v2.webp", class: "w-full" }
                    }
                },
            }
        }
    }
}

#[allow(clippy::too_many_lines)]
fn Protocols() -> Element {
    rsx! {
        HomeSlide {
            HomeBigTitle { title: "But how do we test these constructs in Dandelion?".to_string() }

            div { class: "w-full max-w-7xl grid gap-4 grid-cols-1 sm:grid-cols-2 lg:grid-cols-4",
                BlockView { block: Block {
                    image: "https://static.igem.wiki/teams/5088/wiki/images/home/protoplast-v2.webp".into(),
                    hover_image: None,
                    title: FormattedText { elements: vec![FormattedTextElement::InternalLink { path: "/plant-transformation#2-protoplast-transformation".to_string(), content: "Transient Protoplast Transformations".into() }] },
                    text: FormattedText { elements: vec![
                        FormattedTextElement::Phrase { phrase: "Single-cell".into() },
                        FormattedTextElement::Break {},
                        FormattedTextElement::Phrase { phrase: "High-throughput".into() },
                        FormattedTextElement::Break {},
                        FormattedTextElement::Phrase { phrase: "Transient assay".into() },
                    ]},
                }}
                BlockView { block: Block {
                    image: "https://static.igem.wiki/teams/5088/wiki/images/home/leaf-infiltration-v2.webp".into(),
                    hover_image: None,
                    title: FormattedText { elements: vec![FormattedTextElement::InternalLink { path: "/plant-transformation#1-leaf-infiltration".to_string(), content: "Transient Leaf Infiltrations".into() }] },
                    text: FormattedText { elements: vec![
                        FormattedTextElement::Phrase { phrase: "Using ".into() },
                        FormattedTextElement::Italic { content: "Agrobacterium".into() },
                        FormattedTextElement::Break {},
                        FormattedTextElement::Phrase { phrase: "to transiently transform".into() },
                        FormattedTextElement::Break {},
                        FormattedTextElement::Phrase { phrase: "Dandelion leaves".into() },
                    ]},
                }}
                BlockView { block: Block {
                    image: "https://static.igem.wiki/teams/5088/wiki/images/home/cdb-v2.webp".into(),
                    title: FormattedText { elements: vec![FormattedTextElement::InternalLink { path: "/plant-transformation#3-cutdipbudding".to_string(), content: "Cut-dip-budding".into() }] },
                    hover_image: None,
                    text: FormattedText { elements: vec![
                        FormattedTextElement::Phrase { phrase: "Rapid protocol for".into() },
                        FormattedTextElement::Break {},
                        FormattedTextElement::Phrase { phrase: "creating stably transformed".into() },
                        FormattedTextElement::Break {},
                        FormattedTextElement::Phrase { phrase: "Dandelion plants in 14 days".into() },
                    ]},
                }}
                BlockView { block: Block {
                    image: "https://static.igem.wiki/teams/5088/wiki/images/home/sterile-v2.webp".into(),
                    hover_image: None,
                    title: FormattedText { elements: vec![FormattedTextElement::InternalLink { path: "/plant-transformation#4-sterile-transformation".to_string(), content: "Stable Sterile Transformations".into() }] },
                    text: FormattedText { elements: vec![
                        FormattedTextElement::Phrase { phrase: "Sterile transformation".into() },
                        FormattedTextElement::Break {},
                        FormattedTextElement::Phrase { phrase: "protocol to test root".into() },
                        FormattedTextElement::Break {},
                        FormattedTextElement::Phrase { phrase: "specific gene expression".into() },
                    ]},
                }}
            }
        }
    }
}

fn TwoSpecies() -> Element {
    rsx! {
        HomeSlide {
            HomeSplitView {
                image_left: true,
                left: rsx! {
                    div { class: "relative w-full aspect-square max-w-xl",
                        HomeImageWrapper { class: Some("absolute top-0 left-0 w-[60%]".to_string()),
                            img { src: "https://static.igem.wiki/teams/5088/wiki/images/home/plant-syn-bio1-v2.webp", class: "w-full" }
                        }
                        HomeImageWrapper { class: Some("absolute bottom-0 right-0 w-[80%]".to_string()),
                            img { src: "https://static.igem.wiki/teams/5088/wiki/images/home/plant-syn-bio2-v2.webp", class: "w-full" }
                        }
                    }
                },
                right: rsx! {
                    HomeText {
                        title: "Two non-model plant species for the iGEM community!".to_string(),
                        body: rsx! { "In order to make Dandelion easier to engineer, we developed a whole suite of rapid and easy dandelion transformation protocols. In conjunction with our comprehensive Part collection we aim to establish dandelion as a novel chassis for the iGEM plant community." },
                        link_to: Route::Plant { url_fragment: String::new() },
                        link_text: "Read more about our Plant Synthetic Biology undertakings!".to_string(),
                    }
                },
            }
        }
    }
}

fn Gis() -> Element {
    rsx! {
        HomeSlide {
            HomeBigTitle { title: "How would rubber cultivation look like in the real world?".to_string() }

            HomeImageWrapper { class: Some("w-full max-w-7xl items-center".to_string()),
                img { class: "w-full", src: "https://static.igem.wiki/teams/5088/wiki/images/home/cultivation-zone.webp" }
            }

            div { class: "w-full max-w-3xl font-semibold text-lg text-center mt-8",
                "Through high-resolution geospatial analysis, our team evaluated optimal cultivation zones for rubber trees and dandelions. We’ve expanded on this analysis by mapping the potential impacts of climate change on current production areas and revealed pest risk hotspots that could severely impact the way rubber is currently produced."
                div { class: "mt-8",
                    InternalLink { to: Route::Gis { url_fragment: String::new() }, FormattedTextView { text: "Look into the future of rubber production".into() } }
                    span { class: "font-faSolid", " " }
                }
            }
        }
    }
}

fn Handbook() -> Element {
    rsx! {
        HomeSlide {
            HomeSplitView {
                image_left: false,
                left: rsx! {
                    HomeText {
                        title: "Supporting Future iGEM Endeavors".to_string(),
                        body: rsx! { "Our project has established a strong foundation for a broad range of future dandelion engineering efforts. However, there is still much to explore. To empower future iGEM teams in creating their own dandelion projects, we’ve compiled all the essential resources into a comprehensive handbook, designed to guide teams through their journey." },
                        link_to: Route::from_route_segment("/handbook").unwrap(),
                        link_text: "Discover our handbook!".to_string(),
                    }
                },
                right: rsx! {
                    HomeImageWrapper { class: Some("relative w-full max-w-xl".to_string()),
                        img { src: "https://static.igem.wiki/teams/5088/wiki/images/home/handbook-v2.webp", class: "w-full" }
                    }
                },
            }
        }
    }
}

fn Video() -> Element {
    rsx! {
        div { class: "w-full pb-16",
            HomeSlide {
                div { class: "w-full max-w-5xl",
                    GraphicView { graphic: Graphic::Video {
                        url: "https://video.igem.org/videos/embed/1c4f6ed0-94a5-4a9c-b525-66bc112080c1".to_string(),
                        aspect_ratio: "16 / 9".to_string(),
                        caption: Some("Tarakate - Sustainable Rubber: Facilitating Dandelion Engineering".into()),
                        alt: Some("Aachen: Tarakate - Sustainable Rubber: Facilitating Dandelion Engineering (2025) - Project Promotion [English]".into()),
                    }}
                }
            }
        }
    }
}

#[component]
fn HomeSlide(children: Element) -> Element {
    rsx! {
        div { class: "w-full px-8 sm:px-16 md:px-24 pt-32 flex flex-col items-center", {children} }
    }
}

#[component]
fn HomeBigTitle(title: String) -> Element {
    rsx! {
        div { class: "w-full max-w-5xl font-semibold text-3xl text-center pb-16", "{title}" }
    }
}

#[component]
fn HomeText(title: String, body: Element, #[props(into)] link_to: NavigationTarget, link_text: String) -> Element {
    rsx! {
        div { class: "text-2xl", Bold { "{title}" } }
        div { class: "text-lg", {body} }
        div { class: "mt-8", InternalLink { to: link_to, "{link_text}" } span { class: "font-faSolid", " " } }
    }
}

#[component]
fn HomeImageWrapper(class: Option<String>, children: Element) -> Element {
    let mut all_classes = "rounded-lg overflow-hidden shadow-lg ".to_string();
    if let Some(extra_classes) = class { all_classes.push_str(&extra_classes); }
    rsx! { div { class: all_classes, {children} } }
}

#[component]
fn HomeSplitView(image_left: bool, left: Element, right: Element) -> Element {
    rsx! {
        div {
            class: "w-full max-w-7xl font-semibold grid gap-24 grid-cols-1 grid-rows-[auto] lg:grid-rows-1",
            class: if image_left { "lg:grid-cols-[2fr_3fr]" } else { "lg:grid-cols-[3fr_2fr]" },
            div {
                class: "self-center flex flex-col",
                class: if image_left { "items-center order-1" } else { "items-start order-2 lg:order-1" },
                {left}
            }
            div {
                class: "self-center flex flex-col",
                class: if !image_left { "items-center order-1 lg:order-2" } else { "items-start order-2" },
                {right}
            }
        }
    }
}

/*
index.html Ergänzungen

1. In den <head> der App aufnehmen
   <script src="https://cdn.jsdelivr.net/npm/globe.gl"></script>

2. Init Script am Ende des <body> einfügen oder als separates JS Bundle laden
   <script>
     const markerSvg = `
       <svg class="marker" viewBox="-4 0 36 36" width="36" height="36">
         <path fill="red" d="M14,0 C21.732,0 28,5.641 28,12.6 C28,23.963 14,36 14,36 C14,36 0,24.064 0,12.6 C0,5.641 6.268,0 14,0 Z"></path>
         <circle fill="black" cx="14" cy="14" r="7"></circle>
       </svg>`;

     const markers = [
       { lat: 48.8566, lng: 2.3522, name: "Paris", image: "https://upload.wikimedia.org/wikipedia/commons/e/e6/Paris_Night.jpg", content: "Paris ist die Hauptstadt von Frankreich. Sie ist bekannt für den Eiffelturm und ihre reiche Geschichte." },
       { lat: 40.7128, lng: -74.0060, name: "New York", image: "https://upload.wikimedia.org/wikipedia/commons/4/47/New_york_times_square-terabass.jpg", content: "New York City ist eine der bekanntesten Städte der Welt mit berühmten Sehenswürdigkeiten wie der Freiheitsstatue." }
     ];

     function initGlobe() {
       const overlay = document.getElementById('articleOverlay');
       const overlayTitle = document.getElementById('overlayTitle');
       const overlayContent = document.getElementById('overlayContent');
       const overlayImage = document.getElementById('overlayImage');
       const globeContainer = document.getElementById('globeContainer');
       if (!globeContainer) return;

       const globe = Globe()(globeContainer, { rendererConfig: { alpha: false } })
         .globeImageUrl('https://cdn.jsdelivr.net/npm/three-globe/example/img/earth-blue-marble.jpg')
         .onGlobeReady(() => {
           globe.renderer().setClearColor('#433682');
           const controls = globe.controls();
           controls.enableZoom = false;
           controls.zoomSpeed = 0;
         })
         .htmlElementsData(markers)
         .htmlLat(d => d.lat)
         .htmlLng(d => d.lng)
         .htmlElement(d => {
           const el = document.createElement('div');
           el.innerHTML = markerSvg;
           el.classList.add('marker');
           el.onclick = (e) => {
             e.stopPropagation();
             overlayTitle.textContent = d.name;
             overlayContent.textContent = d.content;
             overlayImage.src = d.image || '';
             overlayImage.style.display = d.image ? 'block' : 'none';
             overlay.classList.add('show');
           };
           return el;
         });

       window.addEventListener('click', () => overlay.classList.remove('show'));
       overlay.addEventListener('click', e => e.stopPropagation());
     }

     if (document.readyState === 'loading') {
       document.addEventListener('DOMContentLoaded', initGlobe);
     } else { initGlobe(); }
   </script>

3. Tailwind Klassen sind bereits im RSX gesetzt. Für das Overlay Öffnen und Schließen wird
   per JS die Klasse 'show' hinzugefügt. Die Transition Styles sind in den Klassen enthalten.
*/
