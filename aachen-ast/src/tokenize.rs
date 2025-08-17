use crate::{
    Block, Body, BodyElement, Float, FormattedText, FormattedTextElement, Graphic, Header, Image,
    ReferenceDetails, WebPage,
};
use proc_macro2::TokenStream;
use quote::{quote, ToTokens};

impl ToTokens for ReferenceDetails {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let ts = match self {
            ReferenceDetails::Doi {
                doi,
                authors,
                title,
                publisher,
                publish_year,
            } => quote! {
                ReferenceDetails::Doi {
                    doi: #doi.to_string(),
                    authors: #authors.to_string(),
                    title: #title.to_string(),
                    publisher: #publisher.to_string(),
                    publish_year: #publish_year,
                }
            },
            ReferenceDetails::Isbn {
                url,
                authors,
                title,
                publisher,
                publish_year,
            } => {
                quote! {
                    ReferenceDetails::Isbn {
                        url: #url.to_string(),
                        authors: #authors.to_string(),
                        title: #title.to_string(),
                        publisher: #publisher.to_string(),
                        publish_year: #publish_year,
                    }
                }
            }
            ReferenceDetails::Web { author, title, url } => quote! {
                ReferenceDetails::Web {
                    author: #author.to_string(),
                    title: #title.to_string(),
                    url: #url.to_string(),
                }
            },
        };

        tokens.extend(ts);
    }
}

impl ToTokens for FormattedTextElement {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let ts = match self {
            FormattedTextElement::Break => quote! {
                FormattedTextElement::Break
            },
            FormattedTextElement::Phrase { phrase } => quote! {
                FormattedTextElement::Phrase { phrase: #phrase.to_string() }
            },
            FormattedTextElement::Protected { content } => quote! {
                FormattedTextElement::Protected { content: #content }
            },
            FormattedTextElement::Italic { content } => quote! {
                FormattedTextElement::Italic { content: #content }
            },
            FormattedTextElement::Bold { content } => quote! {
                FormattedTextElement::Bold { content: #content }
            },
            FormattedTextElement::Mono { content } => quote! {
                FormattedTextElement::Mono { content: #content }
            },
            FormattedTextElement::InternalLink { path, content } => quote! {
                FormattedTextElement::InternalLink { path: #path.to_string(), content: #content }
            },
            FormattedTextElement::ExternalLink { url, content } => quote! {
                FormattedTextElement::ExternalLink { url: #url.to_string(), content: #content }
            },
            FormattedTextElement::Reference { reference_id } => quote! {
                FormattedTextElement::Reference{ reference_id: #reference_id }
            },
            FormattedTextElement::References { reference_ids } => quote! {
                FormattedTextElement::References {
                    reference_ids: vec![
                        #(#reference_ids),*
                    ]
                }
            },
            FormattedTextElement::Listing { entries } => quote! {
                FormattedTextElement::Listing {
                    entries: vec![#(#entries),*]
                }
            },
            FormattedTextElement::Enumeration { entries } => quote! {
                FormattedTextElement::Enumeration {
                    entries: vec![#(#entries),*]
                }
            },
            FormattedTextElement::Image(image) => quote! {
                FormattedTextElement::Image(#image)
            },
        };

        tokens.extend(ts);
    }
}

impl ToTokens for FormattedText {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let elements = &self.elements;

        let ts = quote! {
            FormattedText {
                elements: vec![
                    #(#elements),*
                ]
            }
        };

        tokens.extend(ts);
    }
}

impl ToTokens for Float {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let ts = match self {
            Float::None => quote! { Float::None },
            Float::Left => quote! { Float::Left },
            Float::Right => quote! { Float::Right },
        };
        tokens.extend(ts);
    }
}

impl ToTokens for Image {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let url = &self.url;
        let caption = if let Some(value) = &self.caption {
            quote! {
                Some(#value)
            }
        } else {
            quote! {
                None
            }
        };
        let alt = if let Some(value) = &self.alt {
            quote! {
                Some(#value.to_string())
            }
        } else {
            quote! {
                None
            }
        };
        let max_width = if let Some(value) = &self.max_width {
            quote! {
                Some(#value)
            }
        } else {
            quote! {
                None
            }
        };
        let float = if let Some(value) = &self.float {
            quote! {
                Some(#value)
            }
        } else {
            quote! {
                None
            }
        };
        let ts = quote! {
            Image {
                url: #url.to_string(),
                caption: #caption,
                alt: #alt,
                max_width: #max_width,
                float: #float,
            }
        };
        tokens.extend(ts);
    }
}

impl ToTokens for Graphic {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let ts = match self {
            Graphic::Image(image) => quote! {
                Graphic::Image(#image)
            },
            Graphic::Video {
                url,
                aspect_ratio,
                caption,
                alt,
            } => {
                let caption = if let Some(value) = caption {
                    quote! {
                        Some(#value)
                    }
                } else {
                    quote! {
                        None
                    }
                };
                let alt = if let Some(value) = alt {
                    quote! {
                        Some(#value.to_string())
                    }
                } else {
                    quote! {
                        None
                    }
                };
                quote! {
                    Graphic::Video {
                        url: #url.to_string(),
                        aspect_ratio: #aspect_ratio.to_string(),
                        caption: #caption,
                        alt: #alt,
                    }
                }
            }
            Graphic::Plot {
                aspect_ratio,
                mathjax_config,
                id,
                script,
                caption,
                alt,
            } => {
                let caption = if let Some(value) = caption {
                    quote! {
                        Some(#value)
                    }
                } else {
                    quote! {
                        None
                    }
                };
                let alt = if let Some(value) = alt {
                    quote! {
                        Some(#value.to_string())
                    }
                } else {
                    quote! {
                        None
                    }
                };
                quote! {
                    Graphic::Plot {
                        aspect_ratio: #aspect_ratio.to_string(),
                        mathjax_config: #mathjax_config.to_string(),
                        id: #id.to_string(),
                        script: #script.to_string(),
                        caption: #caption,
                        alt: #alt,
                    }
                }
            }
        };

        tokens.extend(ts);
    }
}

impl ToTokens for Block {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let image = &self.image;
        let hover_image = if let Some(value) = &self.hover_image {
            quote! {
                Some(#value.to_string())
            }
        } else {
            quote! {
                None
            }
        };
        let title = &self.title;
        let text = &self.text;

        let ts = quote! {
            Block {
                image: #image.to_string(),
                hover_image: #hover_image,
                title: #title,
                text: #text,
            }
        };

        tokens.extend(ts);
    }
}

impl ToTokens for BodyElement {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let ts = match self {
            BodyElement::Section { title, id } => quote! {
                BodyElement::Section { title: #title, id: #id.to_string() }
            },
            BodyElement::SubSection { title, id } => quote! {
                BodyElement::SubSection { title: #title, id: #id.to_string() }
            },
            BodyElement::SubSubSection { title, id } => quote! {
                BodyElement::SubSubSection { title: #title, id: #id.to_string() }
            },
            BodyElement::FormattedText(content) => quote! {
                BodyElement::FormattedText(#content)
            },
            BodyElement::Quote { text, author } => quote! {
                BodyElement::Quote { text: #text, author: #author }
            },
            BodyElement::MonoBlock { text } => quote! {
                BodyElement::MonoBlock { text: #text.to_string() }
            },
            BodyElement::Table { fields, caption } => {
                let caption = if let Some(value) = caption {
                    quote! {
                        Some(#value)
                    }
                } else {
                    quote! {
                        None
                    }
                };

                let fields_tokens = fields
                    .iter()
                    .map(|row| {
                        let row_tokens = row
                            .iter()
                            .map(|field| {
                                if let Some(value) = field {
                                    quote! {
                                        Some(#value)
                                    }
                                } else {
                                    quote! {
                                        None
                                    }
                                }
                            })
                            .collect::<Vec<_>>();
                        quote! {
                            vec![
                                #(#row_tokens),*
                            ]
                        }
                    })
                    .collect::<Vec<_>>();

                quote! {
                    BodyElement::Table {
                        fields: vec![
                            #(#fields_tokens),*
                        ],
                        caption: #caption,
                    }
                }
            }
            BodyElement::Graphic(graphic) => quote! {
                BodyElement::Graphic(#graphic)
            },
            BodyElement::GraphicsMatrix { graphics } => quote! {
                BodyElement::GraphicsMatrix {
                    graphics: vec![#(#graphics),*]
                }
            },
            BodyElement::GraphicsSlider { graphics } => quote! {
                BodyElement::GraphicsSlider {
                    graphics: vec![#(#graphics),*]
                }
            },
            BodyElement::Gallery { images } => quote! {
                BodyElement::Gallery {
                    images: vec![#(#images),*]
                }
            },
            BodyElement::BlockBlock { blocks } => quote! {
                BodyElement::BlockBlock { blocks: vec![#(#blocks),*] }
            },
        };

        tokens.extend(ts);
    }
}

impl ToTokens for Body {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let elements = &self.elements;

        let ts = quote! {
            Body {
                elements: vec![
                    #(#elements),*
                ]
            }
        };

        tokens.extend(ts);
    }
}

impl ToTokens for Header {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let title = &self.title;
        let subtitle = if let Some(value) = &self.subtitle {
            quote! {
                Some(#value)
            }
        } else {
            quote! {
                None
            }
        };
        let image = if let Some(value) = &self.image {
            quote! {
                Some(#value.to_string())
            }
        } else {
            quote! {
                None
            }
        };
        let parents = &self
            .parents
            .iter()
            .map(|(title, path)| {
                quote! {
                    (#title.to_string(), #path.to_string())
                }
            })
            .collect::<Vec<_>>();

        let ts = quote! {
            Header {
                title: #title,
                subtitle: #subtitle,
                image: #image,
                parents: vec![#(#parents),*]
            }
        };

        tokens.extend(ts);
    }
}

impl ToTokens for WebPage {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let name = &self.name;
        let path = &self.path;
        let header = &self.header;
        let body = &self.body;
        let references = if let Some(elements) = &self.references {
            quote! {
                Some(vec![
                    #(#elements),*
                ])
            }
        } else {
            quote! {
                None
            }
        };

        let ts = quote! {
            WebPage {
                name: #name.to_string(),
                path: #path.to_string(),
                header: #header,
                body: #body,
                references: #references,
            }
        };

        tokens.extend(ts);
    }
}
