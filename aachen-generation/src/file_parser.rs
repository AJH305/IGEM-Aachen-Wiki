use crate::content_parser::parse_page;
use crate::extensions::StrExtensions;
use crate::generate_pages_helpers::HandmadeWebPage;
use crate::ir::WebPage;
use crate::validation::process_validate_pages;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;
use winnow::Parser;

pub(crate) fn get_processed_validated_pages(
    pages_dir: &Path,
    handmade_pages: &[HandmadeWebPage],
) -> Vec<aachen_ast::WebPage> {
    let mut pages = get_pages(pages_dir);
    process_validate_pages(&mut pages, handmade_pages);
    pages.into_iter().map(Into::into).collect()
}

fn get_pages(pages_dir: &Path) -> Vec<WebPage> {
    let mut pages = Vec::new();

    let walker = WalkDir::new(pages_dir).sort_by_file_name().into_iter();

    // skip pages_dir itself
    for entry in walker.skip(1) {
        let entry = entry.expect("Couldn't unwrap entry");

        // continue if the entry is a directory
        if entry.file_type().is_dir() {
            continue;
        }

        let complete_path = entry
            .path()
            .strip_prefix(pages_dir)
            .expect("Couldn't strip prefix");

        let parent = complete_path
            .parent()
            .expect("Couldn't get parent")
            .to_str()
            .expect("Couldn't convert parent to string")
            .replace('\\', "/");

        let parent = if parent.is_empty() {
            ""
        } else {
            &*format!("/{parent}")
        };

        let file_stem = complete_path
            .file_stem()
            .expect("Couldn't get file stem")
            .to_str()
            .expect("Couldn't convert file stem to string");

        let path = format!("{parent}/{file_stem}");

        let name = path
            .trim_matches('/')
            .split('/')
            .map(|part| part.capitalize_first_letter())
            .collect::<Vec<String>>()
            .join("_")
            .split('-')
            .map(|part| part.capitalize_first_letter())
            .collect::<Vec<String>>()
            .concat();

        let content = fs::read_to_string(entry.path()).unwrap();

        let (header, body) = parse_page
            .parse(&content)
            .unwrap_or_else(|err| panic!("Couldn't parse page [{path}]:\n{err}"));

        pages.push(WebPage {
            name,
            path,
            header,
            body,
            references: None,
        });
    }

    pages
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    fn create_simple_header() -> Header {
        Header {
            title: FormattedText {
                elements: vec![FormattedTextElement::Phrase {
                    phrase: "Page".into(),
                }],
            },
            subtitle: None,
            image: None,
            parents: vec![("Home".into(), "/".into())],
        }
    }

    #[allow(clippy::too_many_lines)]
    fn create_simple_body() -> Body {
        Body {
            elements: vec![
                BodyElement::FormattedText(FormattedText {
                    elements: vec![
                        FormattedTextElement::Phrase { phrase: "Hello World!".into(), },
                        FormattedTextElement::Break,
                        FormattedTextElement::InternalLink {
                            path: "/".into(),
                            content: FormattedText {
                                elements: vec![FormattedTextElement::Phrase {
                                    phrase: "Home".into(),
                                }],
                            },
                        },
                        FormattedTextElement::Phrase { phrase: " ".into() },
                        FormattedTextElement::ExternalLink {
                            url: "https://igem.org/".into(),
                            content: FormattedText {
                                elements: vec![FormattedTextElement::Phrase {
                                    phrase: "iGEM".into(),
                                }],
                            },
                        },
                    ],
                }),
                BodyElement::Graphic(Graphic::Image(Image {
                    url: "https://static.igem.wiki/teams/5088/wiki/images/logo.svg".into(),
                    caption: None,
                    alt: None,
                    max_width: None,
                    float: None,
                })),
                BodyElement::Graphic(Graphic::Video {
                    url: "https://video.igem.org/videos/embed/1c4f6ed0-94a5-4a9c-b525-66bc112080c1".into(),
                    aspect_ratio: "16/9".into(),
                    caption: None,
                    alt: None,
                }),
                BodyElement::GraphicsSlider {
                    graphics: vec![Graphic::Image(Image {
                        url: "https://static.igem.wiki/teams/5088/wiki/images/logo.svg".into(),
                        caption: None,
                        alt: None,
                        max_width: None,
                        float: None,
                    }),Graphic::Video {
                        url: "https://video.igem.org/videos/embed/1c4f6ed0-94a5-4a9c-b525-66bc112080c1".into(),
                        aspect_ratio: "16 / 9".into(),
                        caption: None,
                        alt: None,
                    }],
                },
                BodyElement::FormattedText(
                    FormattedText {
                        elements: vec![
                            FormattedTextElement::Reference(
                                Reference::Link {
                                    reference_id: 1,
                                },
                            ),
                            FormattedTextElement::Phrase { phrase: " ".into() },
                            FormattedTextElement::Reference(
                                Reference::Link {
                                    reference_id: 2,
                                },
                            ),
                            FormattedTextElement::Phrase { phrase: " ".into() },
                            FormattedTextElement::Reference(
                                Reference::Link {
                                    reference_id: 2,
                                },
                            ),
                            FormattedTextElement::Phrase { phrase: " ".into() },
                            FormattedTextElement::Reference(
                                Reference::Link {
                                    reference_id: 3,
                                },
                            ),
                            FormattedTextElement::Phrase { phrase: " ".into() },
                            FormattedTextElement::References {
                                references: vec![
                                    Reference::Link {
                                        reference_id: 1,
                                    },
                                    Reference::Link {
                                        reference_id: 2,
                                    },
                                    Reference::Link {
                                        reference_id: 2,
                                    },
                                    Reference::Link {
                                        reference_id: 3,
                                    },
                                ],
                            },
                        ],
                    },
                ),
            ],
        }
    }

    fn create_simple_references() -> Vec<ReferenceDetails> {
        vec![
            ReferenceDetails::Doi {
                doi: "10.1093/nar/gkae367".into(),
                authors: vec![
                    "A. Elonen".into(),
                    "L. Wimbes".into(),
                    "A. Mohammed".into(),
                    "P. Orponen".into(),
                ],
                title: "DNAforge: a design tool for nucleic acid wireframe nanostructures".into(),
                publisher: "Oxford University Press (OUP)".into(),
                publish_year: 2024,
            },
            ReferenceDetails::Isbn {
                isbn13: "9780517884416".into(),
                isbn10: Some("0517884410".into()),
                url: "https://openlibrary.org/books/OL7707821M/Relativity".into(),
                authors: vec!["Albert Einstein".into()],
                title: "Relativity – The Special and the General Theory".into(),
                publisher: "Three Rivers Press".into(),
                publish_year: 1995,
            },
            ReferenceDetails::Web {
                author: "Wikipedia Contributors".into(),
                title: "International Genetically Engineered Machine".into(),
                url: "https://en.wikipedia.org/wiki/International_Genetically_Engineered_Machine"
                    .into(),
            },
        ]
    }

    fn create_simple_page() -> aachen_ast::WebPage {
        WebPage {
            name: "Page".into(),
            path: "/page".into(),
            header: create_simple_header(),
            body: create_simple_body(),
            references: Some(create_simple_references()),
        }
        .into()
    }

    fn create_standard_pages() -> Vec<HandmadeWebPage> {
        vec![
            HandmadeWebPage {
                name: "Home".into(),
                path: "/".into(),
            },
            HandmadeWebPage {
                name: "HumanPractices".into(),
                path: "/human-practices".into(),
            },
            HandmadeWebPage {
                name: "Contribution".into(),
                path: "/contribution".into(),
            },
            HandmadeWebPage {
                name: "Plant".into(),
                path: "/plant".into(),
            },
            HandmadeWebPage {
                name: "Description".into(),
                path: "/description".into(),
            },
            HandmadeWebPage {
                name: "Attributions".into(),
                path: "/attributions".into(),
            },
            HandmadeWebPage {
                name: "Engineering".into(),
                path: "/engineering".into(),
            },
        ]
    }

    #[rstest]
    #[case("./tests/simple/valid", create_standard_pages())]
    #[should_panic]
    #[case("./tests/simple/invalid-path0", create_standard_pages())]
    #[should_panic]
    #[case("./tests/simple/invalid-path1", create_standard_pages())]
    #[should_panic]
    #[case("./tests/simple/valid", Vec::new())]
    #[should_panic]
    #[case("./tests/simple/invalid-link", create_standard_pages())]
    #[should_panic]
    #[case("./tests/simple/invalid-image0", create_standard_pages())]
    #[should_panic]
    #[case("./tests/simple/invalid-image1", create_standard_pages())]
    #[should_panic]
    #[case("./tests/simple/invalid-video0", create_standard_pages())]
    #[should_panic]
    #[case("./tests/simple/invalid-video1", create_standard_pages())]
    #[should_panic]
    #[case("./tests/simple/invalid-reference0", create_standard_pages())]
    #[should_panic]
    #[case("./tests/simple/invalid-reference1", create_standard_pages())]
    #[should_panic]
    #[case("./tests/simple/invalid-reference2", create_standard_pages())]
    #[should_panic]
    #[case("./tests/simple/invalid-reference3", create_standard_pages())]
    fn test_simple_get_processed_validated_pages(
        #[case] pages_dir: &str,
        #[case] handmade_pages: Vec<HandmadeWebPage>,
    ) {
        let pages = get_processed_validated_pages(Path::new(pages_dir), &handmade_pages);

        assert_eq!(1, pages.len());
        assert_eq!(create_simple_page(), pages[0]);
    }

    #[rstest]
    #[allow(clippy::too_many_lines)]
    fn test_get_processed_validated_pages() {
        let header0 = Header {
            title: FormattedText {
                elements: vec![FormattedTextElement::Phrase {
                    phrase: "Page0".into(),
                }],
            },
            subtitle: Some(FormattedText {
                elements: vec![FormattedTextElement::Phrase {
                    phrase: "Subtitle0".into(),
                }],
            }),
            image: Some("https://static.igem.wiki/teams/5088/wiki/images/logo.svg".into()),
            parents: vec![("Home".into(), "/".into())],
        };
        let header1 = Header {
            title: FormattedText {
                elements: vec![FormattedTextElement::Phrase {
                    phrase: "Page1".into(),
                }],
            },
            subtitle: Some(FormattedText {
                elements: vec![FormattedTextElement::Phrase {
                    phrase: "Subtitle1".into(),
                }],
            }),
            image: None,
            parents: vec![("Home".into(), "/".into())],
        };
        let header2 = Header {
            title: FormattedText {
                elements: vec![FormattedTextElement::Phrase {
                    phrase: "Page2".into(),
                }],
            },
            subtitle: None,
            image: None,
            parents: vec![("Home".into(), "/".into())],
        };

        let body0 = Body {
            elements: vec![
                BodyElement::Section {
                    title: FormattedText {
                        elements: vec![FormattedTextElement::Phrase {
                            phrase: "First Section".into(),
                        }],
                    },
                    id: Some("first-section0".into()),
                },
                BodyElement::FormattedText(FormattedText {
                    elements: vec![FormattedTextElement::Phrase {
                        phrase: "Hello World!".into(),
                    }],
                }),
                BodyElement::Section {
                    title: FormattedText {
                        elements: vec![FormattedTextElement::Phrase {
                            phrase: "Second Section".into(),
                        }],
                    },
                    id: Some("second-section0".into()),
                },
                BodyElement::FormattedText(FormattedText {
                    elements: vec![
                        FormattedTextElement::Phrase {
                            phrase: "Hello again. This is not a new line yet.".into(),
                        },
                        FormattedTextElement::Break,
                        FormattedTextElement::Phrase {
                            phrase: "This is a new line.".into(),
                        },
                    ],
                }),
                BodyElement::FormattedText(FormattedText {
                    elements: vec![FormattedTextElement::Phrase {
                        phrase: "And this is a new paragraph!".into(),
                    }],
                }),
                BodyElement::SubSection {
                    title: FormattedText {
                        elements: vec![FormattedTextElement::Phrase {
                            phrase: "Text-like Elements".into(),
                        }],
                    },
                    id: Some("textlike-elements0".into()),
                },
                BodyElement::SubSubSection {
                    title: FormattedText {
                        elements: vec![FormattedTextElement::Phrase {
                            phrase: "Mono Block".into(),
                        }],
                    },
                    id: Some("mono-block0".into()),
                },
                BodyElement::MonoBlock {
                    text: "This text looks a bit like code.\nI can show off tags: <i Italic>"
                        .into(),
                },
                BodyElement::SubSubSection {
                    title: FormattedText {
                        elements: vec![FormattedTextElement::Phrase {
                            phrase: "Listing".into(),
                        }],
                    },
                    id: Some("listing0".into()),
                },
                BodyElement::FormattedText(FormattedText {
                    elements: vec![FormattedTextElement::Listing {
                        entries: vec![
                            FormattedText {
                                elements: vec![FormattedTextElement::Phrase {
                                    phrase: "First".into(),
                                }],
                            },
                            FormattedText {
                                elements: vec![FormattedTextElement::Phrase {
                                    phrase: "Second".into(),
                                }],
                            },
                        ],
                    }],
                }),
                BodyElement::SubSubSection {
                    title: FormattedText {
                        elements: vec![FormattedTextElement::Phrase {
                            phrase: "Enumeration".into(),
                        }],
                    },
                    id: Some("enumeration0".into()),
                },
                BodyElement::FormattedText(FormattedText {
                    elements: vec![FormattedTextElement::Enumeration {
                        entries: vec![
                            FormattedText {
                                elements: vec![FormattedTextElement::Phrase {
                                    phrase: "First".into(),
                                }],
                            },
                            FormattedText {
                                elements: vec![FormattedTextElement::Phrase {
                                    phrase: "Second".into(),
                                }],
                            },
                        ],
                    }],
                }),
                BodyElement::SubSubSection {
                    title: FormattedText {
                        elements: vec![FormattedTextElement::Phrase {
                            phrase: "Table".into(),
                        }],
                    },
                    id: Some("table0".into()),
                },
                BodyElement::Table {
                    fields: vec![
                        vec![
                            Some(FormattedText {
                                elements: vec![FormattedTextElement::Phrase { phrase: "A".into() }],
                            }),
                            Some(FormattedText {
                                elements: vec![FormattedTextElement::Phrase { phrase: "B".into() }],
                            }),
                            Some(FormattedText {
                                elements: vec![FormattedTextElement::Phrase { phrase: "C".into() }],
                            }),
                        ],
                        vec![
                            Some(FormattedText {
                                elements: vec![FormattedTextElement::Phrase { phrase: "a".into() }],
                            }),
                            Some(FormattedText {
                                elements: vec![FormattedTextElement::Phrase { phrase: "b".into() }],
                            }),
                            Some(FormattedText {
                                elements: vec![FormattedTextElement::Phrase { phrase: "c".into() }],
                            }),
                        ],
                    ],
                    caption: None,
                },
                BodyElement::Section {
                    title: FormattedText {
                        elements: vec![FormattedTextElement::Phrase {
                            phrase: "Graphical Elements".into(),
                        }],
                    },
                    id: Some("graphical-elements0".into()),
                },
                BodyElement::SubSection {
                    title: FormattedText {
                        elements: vec![FormattedTextElement::Phrase {
                            phrase: "Image".into(),
                        }],
                    },
                    id: Some("image0".into()),
                },
                BodyElement::Graphic(Graphic::Image(Image {
                    url: "https://static.igem.wiki/teams/5088/wiki/images/logo.svg".into(),
                    caption: Some(FormattedText {
                        elements: vec![FormattedTextElement::Phrase {
                            phrase: "Our Logo".into(),
                        }],
                    }),
                    alt: Some("A shiny dandelion logo".into()),
                    max_width: None,
                    float: None,
                })),
                BodyElement::SubSection {
                    title: FormattedText {
                        elements: vec![FormattedTextElement::Phrase {
                            phrase: "Images".into(),
                        }],
                    },
                    id: Some("images0".into()),
                },
                BodyElement::GraphicsSlider {
                    graphics: vec![
                        Graphic::Image(Image {
                            url: "https://static.igem.wiki/teams/5088/wiki/images/logo.svg".into(),
                            caption: Some(FormattedText {
                                elements: vec![FormattedTextElement::Phrase {
                                    phrase: "Our Logo".into(),
                                }],
                            }),
                            alt: Some("A shiny dandelion logo".into()),
                            max_width: None,
                            float: None,
                        }),
                        Graphic::Image(Image {
                            url: "https://static.igem.wiki/teams/5088/wiki/images/logo.svg".into(),
                            caption: Some(FormattedText {
                                elements: vec![FormattedTextElement::Phrase {
                                    phrase: "Our Logo Again".into(),
                                }],
                            }),
                            alt: Some("Same as before".into()),
                            max_width: None,
                            float: None,
                        }),
                    ],
                },
            ],
        };
        let body1 = Body {
            elements: vec![BodyElement::FormattedText(FormattedText {
                elements: vec![
                    FormattedTextElement::Phrase {
                        phrase: "Hello World!".into(),
                    },
                    FormattedTextElement::Break,
                    FormattedTextElement::InternalLink {
                        path: "/page0".into(),
                        content: FormattedText {
                            elements: vec![FormattedTextElement::Phrase {
                                phrase: "Page0".into(),
                            }],
                        },
                    },
                    FormattedTextElement::Break,
                    FormattedTextElement::InternalLink {
                        path: "/".into(),
                        content: FormattedText {
                            elements: vec![FormattedTextElement::Phrase {
                                phrase: "Go Home".into(),
                            }],
                        },
                    },
                ],
            })],
        };
        let body2 = body1.clone();

        let page0: aachen_ast::WebPage = WebPage {
            name: "Page0".into(),
            path: "/page0".into(),
            header: header0,
            body: body0,
            references: None,
        }
        .into();
        let page1: aachen_ast::WebPage = WebPage {
            name: "SubDir_Page1".into(),
            path: "/sub-dir/page1".into(),
            header: header1,
            body: body1,
            references: None,
        }
        .into();
        let page2: aachen_ast::WebPage = WebPage {
            name: "SubDir_PageNumber2".into(),
            path: "/sub-dir/page-number2".into(),
            header: header2,
            body: body2,
            references: None,
        }
        .into();

        let pages =
            get_processed_validated_pages(Path::new("./tests/complex"), &create_standard_pages());

        assert_eq!(3, pages.len());
        assert_eq!(page0, pages[0]);
        assert_eq!(page1, pages[2]);
        assert_eq!(page2, pages[1]);
    }
}
