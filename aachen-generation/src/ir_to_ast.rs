use crate::ir::*;

fn authors_to_string(authors: &[String]) -> String {
    if authors.len() > 10 {
        let first_eight = authors
            .iter()
            .take(8)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        let last_two = authors
            .iter()
            .rev()
            .take(2)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        format!("{first_eight} [...] {last_two}")
    } else {
        authors.join(", ")
    }
}

impl From<ReferenceDetails> for aachen_ast::ReferenceDetails {
    fn from(value: ReferenceDetails) -> Self {
        match value {
            ReferenceDetails::Doi {
                doi,
                authors,
                title,
                publisher,
                publish_year,
            } => aachen_ast::ReferenceDetails::Doi {
                doi,
                authors: authors_to_string(&authors),
                title,
                publisher,
                publish_year,
            },
            ReferenceDetails::Isbn {
                isbn13: _isbn13,
                isbn10: _isbn10,
                url,
                authors,
                title,
                publisher,
                publish_year,
            } => aachen_ast::ReferenceDetails::Isbn {
                url,
                authors: authors_to_string(&authors),
                title,
                publisher,
                publish_year,
            },
            ReferenceDetails::Web { author, title, url } => {
                aachen_ast::ReferenceDetails::Web { author, title, url }
            }
        }
    }
}

fn reference_to_id(reference: Reference) -> u32 {
    match reference {
        Reference::Link { reference_id } => reference_id,
        _ => panic!("This reference type shouldn't exist anymore."),
    }
}

impl From<FormattedTextElement> for aachen_ast::FormattedTextElement {
    fn from(value: FormattedTextElement) -> Self {
        match value {
            FormattedTextElement::Break => aachen_ast::FormattedTextElement::Break,
            FormattedTextElement::Space => panic!("Spaces shouldn't exist anymore."),
            FormattedTextElement::Word { .. } => panic!("Words shouldn't exist anymore."),
            FormattedTextElement::Phrase { phrase } => {
                aachen_ast::FormattedTextElement::Phrase { phrase }
            }
            FormattedTextElement::Protected { content } => {
                aachen_ast::FormattedTextElement::Protected {
                    content: content.into(),
                }
            }
            FormattedTextElement::Italic { content } => aachen_ast::FormattedTextElement::Italic {
                content: content.into(),
            },
            FormattedTextElement::Bold { content } => aachen_ast::FormattedTextElement::Bold {
                content: content.into(),
            },
            FormattedTextElement::Mono { content } => aachen_ast::FormattedTextElement::Mono {
                content: content.into(),
            },
            FormattedTextElement::InternalLink { path, content } => {
                aachen_ast::FormattedTextElement::InternalLink {
                    path,
                    content: content.into(),
                }
            }
            FormattedTextElement::ExternalLink { url, content } => {
                aachen_ast::FormattedTextElement::ExternalLink {
                    url,
                    content: content.into(),
                }
            }
            FormattedTextElement::Reference(reference) => {
                aachen_ast::FormattedTextElement::Reference {
                    reference_id: reference_to_id(reference),
                }
            }
            FormattedTextElement::References { references } => {
                aachen_ast::FormattedTextElement::References {
                    reference_ids: references.into_iter().map(reference_to_id).collect(),
                }
            }
            FormattedTextElement::Listing { entries } => {
                aachen_ast::FormattedTextElement::Listing {
                    entries: entries.into_iter().map(Into::into).collect(),
                }
            }
            FormattedTextElement::Enumeration { entries } => {
                aachen_ast::FormattedTextElement::Enumeration {
                    entries: entries.into_iter().map(Into::into).collect(),
                }
            }
            FormattedTextElement::Image(image) => {
                aachen_ast::FormattedTextElement::Image(image.into())
            }
        }
    }
}

impl From<FormattedText> for aachen_ast::FormattedText {
    fn from(value: FormattedText) -> Self {
        aachen_ast::FormattedText {
            elements: value.elements.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<Float> for aachen_ast::Float {
    fn from(value: Float) -> Self {
        match value {
            Float::None => aachen_ast::Float::None,
            Float::Left => aachen_ast::Float::Left,
            Float::Right => aachen_ast::Float::Right,
        }
    }
}

impl From<Image> for aachen_ast::Image {
    fn from(value: Image) -> Self {
        aachen_ast::Image {
            url: value.url,
            caption: value.caption.map(Into::into),
            alt: value.alt.map(Into::into),
            max_width: value.max_width.map(Into::into),
            float: value.float.map(Into::into),
        }
    }
}

impl From<Graphic> for aachen_ast::Graphic {
    fn from(value: Graphic) -> Self {
        match value {
            Graphic::Image(image) => aachen_ast::Graphic::Image(image.into()),
            Graphic::Video {
                url,
                aspect_ratio,
                caption,
                alt,
            } => aachen_ast::Graphic::Video {
                url,
                aspect_ratio,
                caption: caption.map(Into::into),
                alt,
            },
            Graphic::Plot { .. } => panic!("Plots shouldn't exist anymore."),
            Graphic::PlotDetails {
                aspect_ratio,
                mathjax_config,
                id,
                script,
                caption,
                alt,
            } => aachen_ast::Graphic::Plot {
                aspect_ratio,
                mathjax_config,
                id,
                script,
                caption: caption.map(Into::into),
                alt,
            },
        }
    }
}

impl From<Block> for aachen_ast::Block {
    fn from(value: Block) -> Self {
        aachen_ast::Block {
            image: value.image,
            hover_image: value.hover_image.map(Into::into),
            title: value.title.into(),
            text: value.text.into(),
        }
    }
}

impl From<BodyElement> for aachen_ast::BodyElement {
    fn from(value: BodyElement) -> Self {
        match value {
            BodyElement::Section { title, id } => aachen_ast::BodyElement::Section {
                title: title.into(),
                id: id.unwrap(),
            },
            BodyElement::SubSection { title, id } => aachen_ast::BodyElement::SubSection {
                title: title.into(),
                id: id.unwrap(),
            },
            BodyElement::SubSubSection { title, id } => aachen_ast::BodyElement::SubSubSection {
                title: title.into(),
                id: id.unwrap(),
            },
            BodyElement::FormattedText(formatted_text) => {
                aachen_ast::BodyElement::FormattedText(formatted_text.into())
            }
            BodyElement::Quote { text, author } => aachen_ast::BodyElement::Quote {
                text: text.into(),
                author: author.into(),
            },
            BodyElement::MonoBlock { text } => aachen_ast::BodyElement::MonoBlock { text },
            BodyElement::Table { fields, caption } => aachen_ast::BodyElement::Table {
                fields: fields
                    .into_iter()
                    .map(|row| row.into_iter().map(|field| field.map(Into::into)).collect())
                    .collect(),
                caption: caption.map(Into::into),
            },
            BodyElement::Graphic(graphic) => aachen_ast::BodyElement::Graphic(graphic.into()),
            BodyElement::GraphicsMatrix { graphics } => aachen_ast::BodyElement::GraphicsMatrix {
                graphics: graphics.into_iter().map(Into::into).collect(),
            },
            BodyElement::GraphicsSlider { graphics } => aachen_ast::BodyElement::GraphicsSlider {
                graphics: graphics.into_iter().map(Into::into).collect(),
            },
            BodyElement::Gallery { images } => aachen_ast::BodyElement::Gallery {
                images: images.into_iter().map(Into::into).collect(),
            },
            BodyElement::BlockBlock { blocks } => aachen_ast::BodyElement::BlockBlock {
                blocks: blocks.into_iter().map(Into::into).collect(),
            },
        }
    }
}

impl From<Body> for aachen_ast::Body {
    fn from(value: Body) -> Self {
        aachen_ast::Body {
            elements: value.elements.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<Header> for aachen_ast::Header {
    fn from(value: Header) -> Self {
        aachen_ast::Header {
            title: value.title.into(),
            subtitle: value.subtitle.map(Into::into),
            image: value.image,
            parents: value.parents,
        }
    }
}

impl From<WebPage> for aachen_ast::WebPage {
    fn from(value: WebPage) -> Self {
        aachen_ast::WebPage {
            name: value.name,
            path: value.path,
            header: value.header.into(),
            body: value.body.into(),
            references: value
                .references
                .map(|refs| refs.into_iter().map(Into::into).collect()),
        }
    }
}
