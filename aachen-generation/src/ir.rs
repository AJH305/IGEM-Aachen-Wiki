use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter};

/// A String holding a single word
pub type Word = String;

/// A String holding a URL
pub type Url = String;

/// A String with no leading or trailing spaces and only a single space separating words
pub type SimpleText = String;

#[derive(Debug, Clone, PartialEq)]
pub enum Reference {
    Doi {
        doi: Word,
    },
    Isbn {
        isbn: Word,
    },
    Web {
        author: SimpleText,
        title: SimpleText,
        url: Url,
    },
    Link {
        reference_id: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReferenceDetails {
    Doi {
        doi: String,
        authors: Vec<String>,
        title: String,
        publisher: String,
        publish_year: u32,
    },
    Isbn {
        isbn13: String,
        isbn10: Option<String>,
        url: String,
        authors: Vec<String>,
        title: String,
        publisher: String,
        publish_year: u32,
    },
    Web {
        author: SimpleText,
        title: SimpleText,
        url: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum FormattedTextElement {
    Break,
    Space,
    Word { word: Word },
    Phrase { phrase: String },
    Protected { content: FormattedText },
    Italic { content: FormattedText },
    Bold { content: FormattedText },
    Mono { content: FormattedText },
    InternalLink { path: Word, content: FormattedText },
    ExternalLink { url: Url, content: FormattedText },
    Reference(Reference),
    References { references: Vec<Reference> },
    Listing { entries: Vec<FormattedText> },
    Enumeration { entries: Vec<FormattedText> },
    Image(Image),
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormattedText {
    pub elements: Vec<FormattedTextElement>,
}

impl Display for FormattedText {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for element in &self.elements {
            match element {
                FormattedTextElement::Break => write!(f, " ")?,
                FormattedTextElement::Space => write!(f, " ")?,
                FormattedTextElement::Word { word } => write!(f, "{word}")?,
                FormattedTextElement::Phrase { phrase } => write!(f, "{phrase}")?,
                FormattedTextElement::Protected { content }
                | FormattedTextElement::Italic { content }
                | FormattedTextElement::Bold { content }
                | FormattedTextElement::Mono { content }
                | FormattedTextElement::InternalLink { content, .. }
                | FormattedTextElement::ExternalLink { content, .. } => write!(f, "{content}")?,
                FormattedTextElement::Reference { .. }
                | FormattedTextElement::References { .. }
                | FormattedTextElement::Listing { .. }
                | FormattedTextElement::Enumeration { .. }
                | FormattedTextElement::Image(_) => {
                    write!(f, "")?;
                }
            }
        }
        Ok(())
    }
}

impl FormattedText {
    #[must_use]
    pub fn to_id(&self) -> String {
        self.to_string()
            .to_lowercase()
            .split(' ')
            .map(|word| {
                word.chars()
                    .filter(|char| char.is_ascii_lowercase() || char.is_ascii_digit())
                    .collect::<String>()
            })
            .filter(|word| !word.is_empty())
            .collect::<Vec<String>>()
            .join("-")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Float {
    None,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub url: Url,
    pub caption: Option<FormattedText>,
    pub alt: Option<SimpleText>,
    pub max_width: Option<u32>,
    pub float: Option<Float>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Graphic {
    Image(Image),
    Video {
        url: Url,
        aspect_ratio: String,
        caption: Option<FormattedText>,
        alt: Option<SimpleText>,
    },
    Plot {
        file_path: String,
        aspect_ratio: String,
        caption: Option<FormattedText>,
        alt: Option<SimpleText>,
    },
    PlotDetails {
        aspect_ratio: String,
        mathjax_config: String,
        id: String,
        script: String,
        caption: Option<FormattedText>,
        alt: Option<SimpleText>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub image: Url,
    pub hover_image: Option<Url>,
    pub title: FormattedText,
    pub text: FormattedText,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BodyElement {
    Section {
        title: FormattedText,
        id: Option<String>,
    },
    SubSection {
        title: FormattedText,
        id: Option<String>,
    },
    SubSubSection {
        title: FormattedText,
        id: Option<String>,
    },
    FormattedText(FormattedText),
    Quote {
        text: FormattedText,
        author: FormattedText,
    },
    MonoBlock {
        text: String,
    },
    Table {
        fields: Vec<Vec<Option<FormattedText>>>,
        caption: Option<FormattedText>,
    },
    Graphic(Graphic),
    GraphicsMatrix {
        graphics: Vec<Graphic>,
    },
    GraphicsSlider {
        graphics: Vec<Graphic>,
    },
    Gallery {
        images: Vec<Image>,
    },
    BlockBlock {
        blocks: Vec<Block>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub elements: Vec<BodyElement>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Header {
    pub title: FormattedText,
    pub subtitle: Option<FormattedText>,
    pub image: Option<Url>,
    pub parents: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WebPage {
    pub name: String,
    pub path: String,
    pub header: Header,
    pub body: Body,
    pub references: Option<Vec<ReferenceDetails>>,
}
