use crate::ir::{
    Block, Body, BodyElement, Float, FormattedText, FormattedTextElement, Graphic, Header, Image,
    Reference, SimpleText, Url, Word,
};
use validator::ValidateUrl;
use winnow::ascii::{line_ending, multispace0, space0, space1};
use winnow::combinator::{alt, delimited, opt, permutation, preceded, repeat, separated};
use winnow::error::ContextError;
use winnow::stream::Stream;
use winnow::token::take_while;
use winnow::{PResult, Parser};

#[derive(thiserror::Error, Debug)]
enum ParseError {
    #[error("A simple text cannot be empty.")]
    EmptySimpleText,
    #[error("Found too many new lines for a line break or space.")]
    TooManyNewLines,
    #[error("The tag class '{0}' is unexpected or unknown. Expected '{1}'.")]
    UnexpectedTagClass(Word, Word),
    #[error("'{0}' is not a valid URL.")]
    Url(Url),
    #[error("A formatted text cannot be empty.")]
    EmptyFormattedText,
    #[error("Not a number.")]
    NotANumber,
    #[error("Not a float.")]
    NotAFloat,
    #[error("A mono block cannot be empty.")]
    EmptyMonoBlock,
    #[error("A row in a table cannot be empty.")]
    EmptyRow,
    #[error("A table cannot be empty.")]
    EmptyTable,
    #[error("All rows in a table must have the same number of columns.")]
    RowSize,
    #[error("A body cannot be empty.")]
    EmptyBody,
}

fn parse_simple_space(input: &mut &str) -> PResult<()> {
    space1.parse_next(input).map(|_| ())
}

fn parse_new_line_space(input: &mut &str) -> PResult<()> {
    let start = input.checkpoint();

    let res = (space0, line_ending).parse_next(input).map(|_| ());

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_single_new_line_space(input: &mut &str) -> PResult<()> {
    let start = input.checkpoint();

    let res = repeat(1.., parse_new_line_space)
        .try_map(|new_lines: Vec<_>| {
            if new_lines.len() > 1 {
                Err(ParseError::TooManyNewLines)
            } else {
                Ok(())
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_space(input: &mut &str) -> PResult<()> {
    alt((parse_single_new_line_space, parse_simple_space)).parse_next(input)
}

fn parse_space_for_formatted_text(input: &mut &str) -> PResult<FormattedTextElement> {
    parse_space
        .parse_next(input)
        .map(|()| FormattedTextElement::Space)
}

fn parse_word<'s>(input: &mut &'s str) -> PResult<&'s str> {
    take_while(1.., |c| {
        c != ' '
            && c != '\t'
            && c != '\n'
            && c != '\r'
            && c != '\\'
            && c != '<'
            && c != '>'
            && c != '|'
    })
    .parse_next(input)
}

fn parse_escaped_char<'s>(input: &mut &'s str) -> PResult<&'s str> {
    let start = input.checkpoint();

    let res = preceded('\\', alt(("\\", "<", ">", "|"))).parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_escaped_word(input: &mut &str) -> PResult<Word> {
    repeat(1.., alt((parse_word, parse_escaped_char)))
        .parse_next(input)
        .map(|parts: Vec<&str>| parts.concat())
}

fn parse_escaped_word_for_formatted_text(input: &mut &str) -> PResult<FormattedTextElement> {
    parse_escaped_word
        .parse_next(input)
        .map(|word| FormattedTextElement::Word { word })
}

fn parse_simple_text(input: &mut &str) -> PResult<SimpleText> {
    let start = input.checkpoint();

    let res = repeat(
        1..,
        delimited::<&str, (), Word, (), ContextError, _, _, _>(
            repeat(0.., parse_space),
            parse_escaped_word,
            repeat(0.., parse_space),
        ),
    )
    .try_map(|elements: Vec<Word>| {
        if elements.is_empty() {
            Err(ParseError::EmptySimpleText)
        } else {
            Ok(elements.join(" "))
        }
    })
    .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_break(input: &mut &str) -> PResult<FormattedTextElement> {
    let start = input.checkpoint();

    let res = repeat(2.., parse_new_line_space)
        .try_map(|new_lines: Vec<_>| {
            if new_lines.len() > 2 {
                Err(ParseError::TooManyNewLines)
            } else {
                Ok(FormattedTextElement::Break)
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_simple_text_tag(input: &mut &str) -> PResult<(Word, SimpleText)> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, '<'),
        (parse_escaped_word, parse_simple_text),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|(class, content)| (class.to_lowercase(), content));

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_formatted_text_tag(input: &mut &str) -> PResult<(Word, FormattedText)> {
    let start = input.checkpoint();

    let res = delimited(
        '<',
        (parse_escaped_word, parse_formatted_text),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|(class, content)| (class.to_lowercase(), content));

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_protected(input: &mut &str) -> PResult<FormattedTextElement> {
    let start = input.checkpoint();

    let res = parse_formatted_text_tag
        .try_map(|(class, content)| {
            if class == "protected" {
                Ok(FormattedTextElement::Protected { content })
            } else {
                Err(ParseError::UnexpectedTagClass(class, "protected".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_italic(input: &mut &str) -> PResult<FormattedTextElement> {
    let start = input.checkpoint();

    let res = parse_formatted_text_tag
        .try_map(|(class, content)| {
            if class == "italic" || class == "i" {
                Ok(FormattedTextElement::Italic { content })
            } else {
                Err(ParseError::UnexpectedTagClass(class, "italic".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_bold(input: &mut &str) -> PResult<FormattedTextElement> {
    let start = input.checkpoint();

    let res = parse_formatted_text_tag
        .try_map(|(class, content)| {
            if class == "bold" || class == "b" {
                Ok(FormattedTextElement::Bold { content })
            } else {
                Err(ParseError::UnexpectedTagClass(class, "bold".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_mono(input: &mut &str) -> PResult<FormattedTextElement> {
    let start = input.checkpoint();

    let res = parse_formatted_text_tag
        .try_map(|(class, content)| {
            if class == "mono" || class == "m" {
                Ok(FormattedTextElement::Mono { content })
            } else {
                Err(ParseError::UnexpectedTagClass(class, "mono".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_escaped_word_tag(input: &mut &str) -> PResult<(Word, Word)> {
    let start = input.checkpoint();

    let res = delimited(
        '<',
        (
            parse_escaped_word,
            preceded(multispace0, parse_escaped_word),
        ),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|(class, word)| (class.to_lowercase(), word));

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_path_subtag(input: &mut &str) -> PResult<Word> {
    let start = input.checkpoint();

    let res = preceded(multispace0, parse_escaped_word_tag)
        .try_map(|(class, word)| {
            if class == "path" {
                Ok(word)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "path".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_url(input: &mut &str) -> PResult<Url> {
    let start = input.checkpoint();

    let res = parse_escaped_word
        .try_map(|word| {
            if word.validate_url() {
                Ok(word)
            } else {
                Err(ParseError::Url(word))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_url_tag(input: &mut &str) -> PResult<(Word, Url)> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, '<'),
        (parse_escaped_word, preceded(multispace0, parse_url)),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|(class, url)| (class.to_lowercase(), url));

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_url_subtag(input: &mut &str) -> PResult<Url> {
    let start = input.checkpoint();

    let res = parse_url_tag
        .try_map(|(class, url)| {
            if class == "url" {
                Ok(url)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "url".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_content_subtag(input: &mut &str) -> PResult<FormattedText> {
    let start = input.checkpoint();

    let res = preceded(multispace0, parse_formatted_text_tag)
        .try_map(|(class, content)| {
            if class == "content" {
                Ok(content)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "content".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_internal_link(input: &mut &str) -> PResult<FormattedTextElement> {
    let start = input.checkpoint();

    let res = delimited(
        ('<', alt(("link", "l"))),
        permutation((parse_path_subtag, parse_content_subtag)),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|(path, content)| FormattedTextElement::InternalLink { path, content });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_external_link(input: &mut &str) -> PResult<FormattedTextElement> {
    let start = input.checkpoint();

    let res = delimited(
        ('<', alt(("elink", "el"))),
        permutation((parse_url_subtag, parse_content_subtag)),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|(url, content)| FormattedTextElement::ExternalLink { url, content });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_doi_reference(input: &mut &str) -> PResult<Reference> {
    let start = input.checkpoint();

    let res = parse_escaped_word_tag
        .try_map(|(class, word)| {
            if class == "doiref" || class == "doi" {
                Ok(Reference::Doi { doi: word })
            } else {
                Err(ParseError::UnexpectedTagClass(class, "doiref".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_doi_reference_for_formatted_text(input: &mut &str) -> PResult<FormattedTextElement> {
    parse_doi_reference
        .parse_next(input)
        .map(FormattedTextElement::Reference)
}

fn parse_isbn_reference(input: &mut &str) -> PResult<Reference> {
    let start = input.checkpoint();

    let res = parse_escaped_word_tag
        .try_map(|(class, isbn)| {
            if class == "isbnref" || class == "isbn" {
                Ok(Reference::Isbn {
                    isbn: isbn.replace('-', ""),
                })
            } else {
                Err(ParseError::UnexpectedTagClass(class, "isbnref".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_isbn_reference_for_formatted_text(input: &mut &str) -> PResult<FormattedTextElement> {
    parse_isbn_reference
        .parse_next(input)
        .map(FormattedTextElement::Reference)
}

fn parse_simple_author_subtag(input: &mut &str) -> PResult<SimpleText> {
    let start = input.checkpoint();

    let res = parse_simple_text_tag
        .try_map(|(class, content)| {
            if class == "author" {
                Ok(content)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "author".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_simple_title_subtag(input: &mut &str) -> PResult<SimpleText> {
    let start = input.checkpoint();

    let res = parse_simple_text_tag
        .try_map(|(class, content)| {
            if class == "title" {
                Ok(content)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "title".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_formatted_title_subtag(input: &mut &str) -> PResult<FormattedText> {
    let start = input.checkpoint();

    let res = preceded(multispace0, parse_formatted_text_tag)
        .try_map(|(class, content)| {
            if class == "title" {
                Ok(content)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "title".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_web_reference(input: &mut &str) -> PResult<Reference> {
    let start = input.checkpoint();

    let res = delimited(
        ('<', alt(("webref", "web"))),
        permutation((
            parse_simple_author_subtag,
            parse_simple_title_subtag,
            parse_url_subtag,
        )),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|(author, title, url)| Reference::Web { author, title, url });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_web_reference_for_formatted_text(input: &mut &str) -> PResult<FormattedTextElement> {
    parse_web_reference
        .parse_next(input)
        .map(FormattedTextElement::Reference)
}

fn parse_references(input: &mut &str) -> PResult<FormattedTextElement> {
    let start = input.checkpoint();

    let res = delimited(
        ('<', alt(("references", "refs"))),
        repeat(
            1..,
            alt((
                preceded(multispace0, parse_doi_reference),
                preceded(multispace0, parse_isbn_reference),
                preceded(multispace0, parse_web_reference),
            )),
        ),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|references: Vec<Reference>| FormattedTextElement::References { references });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_float_image(input: &mut &str) -> PResult<FormattedTextElement> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, '<', alt(("floatimage", "floatimg"))),
        permutation((
            parse_url_subtag,
            opt(parse_caption_subtag),
            opt(parse_alt_subtag),
            opt(parse_max_width_subtag),
            opt(parse_float_subtag),
        )),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|(url, caption, alt, max_width, float)| {
        FormattedTextElement::Image(Image {
            url,
            caption,
            alt,
            max_width,
            float,
        })
    });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

#[allow(clippy::too_many_lines)]
fn parse_formatted_text(input: &mut &str) -> PResult<FormattedText> {
    let start = input.checkpoint();

    let res = repeat(
        1..,
        alt((
            parse_break,
            parse_space_for_formatted_text,
            parse_escaped_word_for_formatted_text,
            parse_protected,
            parse_italic,
            parse_bold,
            parse_mono,
            parse_internal_link,
            parse_external_link,
            parse_doi_reference_for_formatted_text,
            parse_isbn_reference_for_formatted_text,
            parse_web_reference_for_formatted_text,
            parse_references,
            parse_listing,
            parse_enumeration,
            parse_float_image,
        )),
    )
    .try_map(|elements: Vec<FormattedTextElement>| {
        let mut cleaned_elements: Vec<FormattedTextElement> = Vec::new();

        // merge break, spaces and words, remove spaces around breaks, listings, enumerations and images
        for element in elements {
            match element {
                FormattedTextElement::Break => {
                    // remove spaces before breaks
                    if let Some(FormattedTextElement::Space) = cleaned_elements.last() {
                        cleaned_elements.pop();
                    }

                    // avoid double breaks and breaks after images
                    if let Some(FormattedTextElement::Break | FormattedTextElement::Image(_)) =
                        cleaned_elements.last()
                    {
                    } else {
                        cleaned_elements.push(element);
                    }
                }
                FormattedTextElement::Space => {
                    // avoid spaces after breaks, spaces listings, enumerations and images
                    if let Some(
                        FormattedTextElement::Break
                        | FormattedTextElement::Space
                        | FormattedTextElement::Listing { .. }
                        | FormattedTextElement::Enumeration { .. }
                        | FormattedTextElement::Image(_),
                    ) = cleaned_elements.last()
                    {
                    } else {
                        cleaned_elements.push(element);
                    }
                }
                FormattedTextElement::Word { ref word } => {
                    // merge words
                    if let Some(FormattedTextElement::Word {
                        word: ref mut last_word,
                    }) = cleaned_elements.last_mut()
                    {
                        last_word.push_str(word);
                    } else {
                        cleaned_elements.push(element);
                    }
                }
                FormattedTextElement::Listing { .. } | FormattedTextElement::Enumeration { .. } => {
                    // remove spaces before listings and enumerations
                    if let Some(FormattedTextElement::Space) = cleaned_elements.last() {
                        cleaned_elements.pop();
                    }

                    cleaned_elements.push(element);
                }
                FormattedTextElement::Image(_) => {
                    // remove spaces before images
                    if let Some(FormattedTextElement::Space) = cleaned_elements.last() {
                        cleaned_elements.pop();
                    }

                    cleaned_elements.push(element);
                }
                _ => cleaned_elements.push(element),
            }
        }

        // remove trailing and leading breaks
        if let Some(FormattedTextElement::Break) = cleaned_elements.last() {
            cleaned_elements.pop();
        }
        if let Some(FormattedTextElement::Break) = cleaned_elements.first() {
            cleaned_elements.remove(0);
        }

        // remove trailing and leading spaces
        if let Some(FormattedTextElement::Space) = cleaned_elements.last() {
            cleaned_elements.pop();
        }
        if let Some(FormattedTextElement::Space) = cleaned_elements.first() {
            cleaned_elements.remove(0);
        }

        let mut merged_elements: Vec<FormattedTextElement> = Vec::new();

        // merge spaces and words into phrases
        for element in cleaned_elements {
            match element {
                FormattedTextElement::Space => {
                    // merge space into phrase
                    if let Some(FormattedTextElement::Phrase { ref mut phrase }) =
                        merged_elements.last_mut()
                    {
                        phrase.push(' ');
                    } else {
                        merged_elements.push(FormattedTextElement::Phrase { phrase: " ".into() });
                    }
                }
                FormattedTextElement::Word { ref word } => {
                    // merge word into phrase
                    if let Some(FormattedTextElement::Phrase { ref mut phrase }) =
                        merged_elements.last_mut()
                    {
                        phrase.push_str(word);
                    } else {
                        merged_elements.push(FormattedTextElement::Phrase {
                            phrase: word.clone(),
                        });
                    }
                }
                _ => merged_elements.push(element),
            }
        }

        if merged_elements.is_empty() {
            Err(ParseError::EmptyFormattedText)
        } else {
            Ok(FormattedText {
                elements: merged_elements,
            })
        }
    })
    .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_section(input: &mut &str) -> PResult<BodyElement> {
    let start = input.checkpoint();

    let res = preceded(multispace0, parse_formatted_text_tag)
        .try_map(|(class, content)| {
            if class == "section" || class == "sec" {
                Ok(BodyElement::Section {
                    title: content,
                    id: None,
                })
            } else {
                Err(ParseError::UnexpectedTagClass(class, "section".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_subsection(input: &mut &str) -> PResult<BodyElement> {
    let start = input.checkpoint();

    let res = preceded(multispace0, parse_formatted_text_tag)
        .try_map(|(class, content)| {
            if class == "subsection" || class == "subsec" {
                Ok(BodyElement::SubSection {
                    title: content,
                    id: None,
                })
            } else {
                Err(ParseError::UnexpectedTagClass(class, "subsection".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_subsubsection(input: &mut &str) -> PResult<BodyElement> {
    let start = input.checkpoint();

    let res = preceded(multispace0, parse_formatted_text_tag)
        .try_map(|(class, content)| {
            if class == "subsubsection" || class == "subsubsec" {
                Ok(BodyElement::SubSubSection {
                    title: content,
                    id: None,
                })
            } else {
                Err(ParseError::UnexpectedTagClass(
                    class,
                    "subsubsection".into(),
                ))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_paragraph(input: &mut &str) -> PResult<()> {
    let start = input.checkpoint();

    let res = repeat(3.., parse_new_line_space).parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_formatted_text_for_body(input: &mut &str) -> PResult<BodyElement> {
    parse_formatted_text
        .parse_next(input)
        .map(BodyElement::FormattedText)
}

fn parse_text_subtag(input: &mut &str) -> PResult<FormattedText> {
    let start = input.checkpoint();

    let res = preceded(multispace0, parse_formatted_text_tag)
        .try_map(|(class, content)| {
            if class == "text" {
                Ok(content)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "text".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_formatted_author_subtag(input: &mut &str) -> PResult<FormattedText> {
    let start = input.checkpoint();

    let res = preceded(multispace0, parse_formatted_text_tag)
        .try_map(|(class, content)| {
            if class == "author" {
                Ok(content)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "author".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_quote(input: &mut &str) -> PResult<BodyElement> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, "<quote"),
        permutation((parse_text_subtag, parse_formatted_author_subtag)),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|(text, author)| BodyElement::Quote { text, author });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_text<'s>(input: &mut &'s str) -> PResult<&'s str> {
    take_while(1.., |c| c != '\\' && c != '<' && c != '>' && c != '|').parse_next(input)
}

fn parse_escaped_text(input: &mut &str) -> PResult<String> {
    repeat(1.., alt((parse_text, parse_escaped_char)))
        .parse_next(input)
        .map(|parts: Vec<&str>| parts.concat())
}

fn parse_mono_block(input: &mut &str) -> PResult<BodyElement> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, '<', alt(("monoblock", "mb"))),
        parse_escaped_text,
        (multispace0, '>'),
    )
    .try_map(|text| {
        let text = text.trim();
        if text.is_empty() {
            Err(ParseError::EmptyMonoBlock)
        } else {
            Ok(BodyElement::MonoBlock { text: text.into() })
        }
    })
    .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_entry_subtag(input: &mut &str) -> PResult<FormattedText> {
    let start = input.checkpoint();

    let res = preceded(multispace0, parse_formatted_text_tag)
        .try_map(|(class, content)| {
            if class == "entry" || class == "e" {
                Ok(content)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "entry".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_listing(input: &mut &str) -> PResult<FormattedTextElement> {
    let start = input.checkpoint();

    let res = delimited(
        ('<', alt(("listing", "list"))),
        repeat(1.., parse_entry_subtag),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|entries: Vec<FormattedText>| FormattedTextElement::Listing { entries });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_enumeration(input: &mut &str) -> PResult<FormattedTextElement> {
    let start = input.checkpoint();

    let res = delimited(
        ('<', alt(("enumeration", "enum"))),
        repeat(1.., parse_entry_subtag),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|entries: Vec<FormattedText>| FormattedTextElement::Enumeration { entries });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_row_subtag(input: &mut &str) -> PResult<Vec<Option<FormattedText>>> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, "<row"),
        separated(0.., preceded(multispace0, opt(parse_formatted_text)), '|'),
        (multispace0, '>'),
    )
    .try_map(|fields: Vec<Option<FormattedText>>| {
        if fields.is_empty() {
            return Err(ParseError::EmptyRow);
        }
        Ok(fields)
    })
    .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_table(input: &mut &str) -> PResult<BodyElement> {
    let start = input.checkpoint();

    let res = delimited(
        ((multispace0, '<'), alt(("table", "tab"))),
        (repeat(0.., parse_row_subtag), opt(parse_caption_subtag)),
        (multispace0, '>'),
    )
    .try_map(
        |(fields, caption): (Vec<Vec<Option<FormattedText>>>, Option<FormattedText>)| {
            if fields.is_empty() {
                return Err(ParseError::EmptyTable);
            }
            let len = fields[0].len();
            if fields.iter().any(|row| row.len() != len) {
                return Err(ParseError::RowSize);
            }
            Ok(BodyElement::Table { fields, caption })
        },
    )
    .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_caption_subtag(input: &mut &str) -> PResult<FormattedText> {
    let start = input.checkpoint();

    let res = preceded(multispace0, parse_formatted_text_tag)
        .try_map(|(class, content)| {
            if class == "caption" {
                Ok(content)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "caption".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_alt_subtag(input: &mut &str) -> PResult<SimpleText> {
    let start = input.checkpoint();

    let res = parse_simple_text_tag
        .try_map(|(class, content)| {
            if class == "alt" {
                Ok(content)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "alt".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_max_width_subtag(input: &mut &str) -> PResult<u32> {
    let start = input.checkpoint();

    let res = preceded(multispace0, parse_escaped_word_tag)
        .try_map(|(class, word)| {
            if class == "width" {
                if let Ok(max_width) = word.parse::<u32>() {
                    Ok(max_width)
                } else {
                    Err(ParseError::NotANumber)
                }
            } else {
                Err(ParseError::UnexpectedTagClass(class, "width".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_float_subtag(input: &mut &str) -> PResult<Float> {
    let start = input.checkpoint();

    let res = preceded(multispace0, parse_escaped_word_tag)
        .try_map(|(class, word)| {
            if class == "float" {
                let word = word.to_lowercase();
                match word.as_str() {
                    "none" => Ok(Float::None),
                    "left" => Ok(Float::Left),
                    "right" => Ok(Float::Right),
                    _ => Err(ParseError::NotAFloat),
                }
            } else {
                Err(ParseError::UnexpectedTagClass(class, "float".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_image(input: &mut &str) -> PResult<Image> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, '<', alt(("image", "img"))),
        permutation((
            parse_url_subtag,
            opt(parse_caption_subtag),
            opt(parse_alt_subtag),
            opt(parse_max_width_subtag),
            opt(parse_float_subtag),
        )),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|(url, caption, alt, max_width, float)| Image {
        url,
        caption,
        alt,
        max_width,
        float,
    });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_image_for_graphic(input: &mut &str) -> PResult<Graphic> {
    parse_image.parse_next(input).map(Graphic::Image)
}

fn parse_aspect_ratio_subtag(input: &mut &str) -> PResult<SimpleText> {
    let start = input.checkpoint();

    let res = parse_simple_text_tag
        .try_map(|(class, content)| {
            if class == "aspectratio" || class == "aspect" || class == "ratio" {
                Ok(content)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "aspectratio".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_video(input: &mut &str) -> PResult<Graphic> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, '<', alt(("video", "vid"))),
        permutation((
            parse_url_subtag,
            parse_aspect_ratio_subtag,
            opt(parse_caption_subtag),
            opt(parse_alt_subtag),
        )),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|(url, aspect_ratio, caption, alt)| Graphic::Video {
        url,
        aspect_ratio,
        caption,
        alt,
    });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_file_path_subtag(input: &mut &str) -> PResult<SimpleText> {
    let start = input.checkpoint();

    let res = parse_simple_text_tag
        .try_map(|(class, content)| {
            if class == "filepath" || class == "file" || class == "path" {
                Ok(content)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "filepath".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_plot(input: &mut &str) -> PResult<Graphic> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, "<plot"),
        permutation((
            parse_file_path_subtag,
            parse_aspect_ratio_subtag,
            opt(parse_caption_subtag),
            opt(parse_alt_subtag),
        )),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|(file_path, aspect_ratio, caption, alt)| Graphic::Plot {
        file_path,
        aspect_ratio,
        caption,
        alt,
    });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_graphic(input: &mut &str) -> PResult<Graphic> {
    let start = input.checkpoint();

    let res = alt((parse_image_for_graphic, parse_video, parse_plot)).parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_graphic_for_body(input: &mut &str) -> PResult<BodyElement> {
    parse_graphic.parse_next(input).map(BodyElement::Graphic)
}

fn parse_graphics_matrix(input: &mut &str) -> PResult<BodyElement> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, "<matrix"),
        repeat(1.., parse_graphic),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|graphics: Vec<Graphic>| BodyElement::GraphicsMatrix { graphics });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_graphics_slider(input: &mut &str) -> PResult<BodyElement> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, "<slider"),
        repeat(1.., parse_graphic),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|graphics: Vec<Graphic>| BodyElement::GraphicsSlider { graphics });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_subtitle_subtag(input: &mut &str) -> PResult<FormattedText> {
    let start = input.checkpoint();

    let res = preceded(multispace0, parse_formatted_text_tag)
        .try_map(|(class, content)| {
            if class == "subtitle" {
                Ok(content)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "subtitle".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_gallery(input: &mut &str) -> PResult<BodyElement> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, "<gallery"),
        repeat(1.., parse_image),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|images: Vec<Image>| BodyElement::Gallery { images });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_block_subtag(input: &mut &str) -> PResult<Block> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, "<block"),
        permutation((
            parse_image_subtag,
            opt(parse_image_subtag),
            parse_formatted_title_subtag,
            parse_text_subtag,
        )),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|(image, hover_image, title, text)| Block {
        image,
        hover_image,
        title,
        text,
    });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_block_block(input: &mut &str) -> PResult<BodyElement> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, "<blockblock"),
        repeat(1.., parse_block_subtag),
        (multispace0, '>'),
    )
    .parse_next(input)
    .map(|blocks: Vec<Block>| BodyElement::BlockBlock { blocks });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_body(input: &mut &str) -> PResult<Body> {
    let start = input.checkpoint();

    let res = delimited(
        multispace0,
        repeat(
            0..,
            preceded(
                opt(parse_paragraph),
                alt((
                    parse_section,
                    parse_subsection,
                    parse_subsubsection,
                    parse_formatted_text_for_body,
                    parse_quote,
                    parse_mono_block,
                    parse_table,
                    parse_graphic_for_body,
                    parse_graphics_matrix,
                    parse_graphics_slider,
                    parse_gallery,
                    parse_block_block,
                )),
            ),
        ),
        multispace0,
    )
    .try_map(|elements: Vec<BodyElement>| {
        if elements.is_empty() {
            Err(ParseError::EmptyBody)
        } else {
            Ok(Body { elements })
        }
    })
    .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_image_subtag(input: &mut &str) -> PResult<Url> {
    let start = input.checkpoint();

    let res = parse_url_tag
        .try_map(|(class, url)| {
            if class == "image" || class == "img" {
                Ok(url)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "image".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_parent_subtag(input: &mut &str) -> PResult<Word> {
    let start = input.checkpoint();

    let res = preceded(multispace0, parse_escaped_word_tag)
        .try_map(|(class, word)| {
            if class == "parent" {
                Ok(word)
            } else {
                Err(ParseError::UnexpectedTagClass(class, "parent".into()))
            }
        })
        .parse_next(input);

    if res.is_err() {
        input.reset(&start);
    }

    res
}

fn parse_header(input: &mut &str) -> PResult<Header> {
    let start = input.checkpoint();

    let res = delimited(
        (multispace0, "<header"),
        permutation((
            parse_formatted_title_subtag,
            opt(parse_subtitle_subtag),
            opt(parse_image_subtag),
            opt(parse_parent_subtag),
        )),
        (multispace0, '>', multispace0),
    )
    .parse_next(input)
    .map(|(title, subtitle, image, parent)| Header {
        title,
        subtitle,
        image,
        parents: if let Some(parent) = parent {
            vec![(String::new(), parent)]
        } else {
            Vec::new()
        },
    });

    if res.is_err() {
        input.reset(&start);
    }

    res
}

pub(crate) fn parse_page(input: &mut &str) -> PResult<(Header, Body)> {
    (parse_header, parse_body).parse_next(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case("", "", false)]
    #[case(" ", "", true)]
    #[case("  ", "", true)]
    #[case(" \t \t", "", true)]
    #[case("a ", "a ", false)]
    #[case("  a  ", "a  ", true)]
    fn test_parse_simple_space(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] found_space: bool,
    ) {
        let res = parse_simple_space(&mut input);

        assert_eq!(found_space, res.is_ok());
        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", false)]
    #[case(" ", " ", false)]
    #[case("  ", "  ", false)]
    #[case(" \t \t", " \t \t", false)]
    #[case("a ", "a ", false)]
    #[case("\n", "", true)]
    #[case("  \n", "", true)]
    #[case("  \n \ta  ", " \ta  ", true)]
    #[case("  \n \t\n  ", "  \n \t\n  ", false)]
    fn test_parse_new_line_space(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] found_space: bool,
    ) {
        let res = parse_single_new_line_space(&mut input);

        assert_eq!(found_space, res.is_ok());
        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", false)]
    #[case(" ", "", true)]
    #[case("  ", "", true)]
    #[case(" \t \t", "", true)]
    #[case("a ", "a ", false)]
    #[case("\n", "", true)]
    #[case("  \n", "", true)]
    #[case("  \n \ta  ", " \ta  ", true)]
    #[case("  \n \t\n  ", "\n \t\n  ", true)]
    fn test_parse_space(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] found_space: bool,
    ) {
        let res = parse_space(&mut input);

        assert_eq!(found_space, res.is_ok());
        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("  abc", "  abc", None)]
    #[case("abc", "", Some("abc"))]
    #[case("abc  abc", "  abc", Some("abc"))]
    #[case("<abc", "<abc", None)]
    #[case(">abc", ">abc", None)]
    #[case("\\abc", "\\abc", None)]
    #[case("\nabc", "\nabc", None)]
    #[case("<abc", "<abc", None)]
    #[case(">abc", ">abc", None)]
    #[case("|abc", "|abc", None)]
    #[case("\"'.?abc!", "", Some("\"'.?abc!"))]
    fn test_parse_word(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<&str>,
    ) {
        let res = parse_word(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(word) => {
                assert!(res.is_ok());
                assert_eq!(word, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("  abc", "  abc", None)]
    #[case("abc", "abc", None)]
    #[case("abc  abc", "abc  abc", None)]
    #[case("<abc", "<abc", None)]
    #[case(">abc", ">abc", None)]
    #[case("\\abc", "\\abc", None)]
    #[case("\nabc", "\nabc", None)]
    #[case("\"'.?abc!", "\"'.?abc!", None)]
    #[case("\\<abc", "abc", Some("<"))]
    #[case("\\>abc", "abc", Some(">"))]
    #[case("\\|abc", "abc", Some("|"))]
    #[case("\\\\abc", "abc", Some("\\"))]
    fn test_parse_escaped_char(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<&str>,
    ) {
        let res = parse_escaped_char(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(word) => {
                assert!(res.is_ok());
                assert_eq!(word, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("  abc", "  abc", None)]
    #[case("abc", "", Some("abc"))]
    #[case("abc  abc", "  abc", Some("abc"))]
    #[case("<abc", "<abc", None)]
    #[case(">abc", ">abc", None)]
    #[case("\\abc", "\\abc", None)]
    #[case("\nabc", "\nabc", None)]
    #[case("\"'.?abc!", "", Some("\"'.?abc!"))]
    #[case("\\<abc", "", Some("<abc"))]
    #[case("\\>abc", "", Some(">abc"))]
    #[case("\\\\abc", "", Some("\\abc"))]
    #[case("abc\\>", "", Some("abc>"))]
    fn test_parse_escaped_word(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<&str>,
    ) {
        let res = parse_escaped_word(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(word) => {
                assert!(res.is_ok());
                assert_eq!(word, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("<abc", "<abc", None)]
    #[case(">abc", ">abc", None)]
    #[case("\\abc", "\\abc", None)]
    #[case("abc", "", Some("abc".into()))]
    #[case("  abc  ", "", Some("abc".into()))]
    #[case("abc  def", "", Some("abc def".into()))]
    #[case("  abc  \ndef", "", Some("abc def".into()))]
    #[case("  abc  \n def \n\nghi", "\n\nghi", Some("abc def".into()))]
    #[case("\nabc", "", Some("abc".into()))]
    #[case("\"'.?abc!", "", Some("\"'.?abc!".into()))]
    #[case("\\<abc", "", Some("<abc".into()))]
    #[case("\\>abc", "", Some(">abc".into()))]
    #[case("\\\\abc", "", Some("\\abc".into()))]
    #[case("\\\\abc <abc> abc", "<abc> abc", Some("\\abc".into()))]
    fn test_parse_simple_text(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<SimpleText>,
    ) {
        let res = parse_simple_text(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(text) => {
                assert!(res.is_ok());
                assert_eq!(text, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", false)]
    #[case(" ", " ", false)]
    #[case("\n", "\n", false)]
    #[case("  \n ", "  \n ", false)]
    #[case("\n\n", "", true)]
    #[case("\n\n\n", "\n\n\n", false)]
    #[case("\t \n\n   \n", "\t \n\n   \n", false)]
    #[case("abc \n\n", "abc \n\n", false)]
    #[case("\n\n abc \n\n abc", " abc \n\n abc", true)]
    fn test_parse_break(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] found_space: bool,
    ) {
        let res = parse_break(&mut input);

        assert_eq!(found_space, res.is_ok());
        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <tag1 ABC>", "abc <tag1 ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag1 ABC>", "", Some(("tag1".into(), "ABC".into())))]
    #[case("\t\n  <tag1 ABC> abc", " abc", Some(("tag1".into(), "ABC".into())))]
    fn test_parse_simple_text_tag(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<(Word, SimpleText)>,
    ) {
        let res = parse_simple_text_tag(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(tag) => {
                assert!(res.is_ok());
                assert_eq!(tag, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <tag ABC>", "abc <tag ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("\t\n  <tag ABC> abc", "\t\n  <tag ABC> abc", None)]
    #[case("<tag ABC>", "", Some(("tag".into(), FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ABC".into() }] })))]
    fn test_parse_formatted_text_tag(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<(Word, FormattedText)>,
    ) {
        let res = parse_formatted_text_tag(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(tag) => {
                assert!(res.is_ok());
                assert_eq!(tag, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <protected ABC>", "abc <protected ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("\t\n  <protected ABC> abc", "\t\n  <protected ABC> abc", None)]
    #[case("<protected ABC>", "", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("<protected <i ABC> abc>", "", Some(vec![FormattedTextElement::Italic { content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ABC".into() }] } }, FormattedTextElement::Phrase { phrase: " abc".into() }]))]
    fn test_parse_protected(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<FormattedTextElement>>,
    ) {
        let res = parse_protected(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(elements) => {
                assert!(res.is_ok());
                assert_eq!(
                    FormattedTextElement::Protected {
                        content: FormattedText { elements }
                    },
                    res.unwrap()
                );
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <i ABC>", "abc <i ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("\t\n  <i ABC> abc", "\t\n  <i ABC> abc", None)]
    #[case("<i ABC>", "", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("<italic ABC>", "", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("<i <b ABC> abc>", "", Some(vec![FormattedTextElement::Bold { content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ABC".into() }] } }, FormattedTextElement::Phrase { phrase: " abc".into() }]))]
    fn test_parse_italic(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<FormattedTextElement>>,
    ) {
        let res = parse_italic(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(elements) => {
                assert!(res.is_ok());
                assert_eq!(
                    FormattedTextElement::Italic {
                        content: FormattedText { elements }
                    },
                    res.unwrap()
                );
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <b ABC>", "abc <b ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("\t\n  <b ABC> abc", "\t\n  <b ABC> abc", None)]
    #[case("<b ABC>", "", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("<bold ABC>", "", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("<b <m ABC> abc>", "", Some(vec![FormattedTextElement::Mono { content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ABC".into() }] } }, FormattedTextElement::Phrase { phrase: " abc".into() }]))]
    fn test_parse_bold(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<FormattedTextElement>>,
    ) {
        let res = parse_bold(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(elements) => {
                assert!(res.is_ok());
                assert_eq!(
                    FormattedTextElement::Bold {
                        content: FormattedText { elements }
                    },
                    res.unwrap()
                );
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <m ABC>", "abc <m ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("\t\n  <m ABC> abc", "\t\n  <m ABC> abc", None)]
    #[case("<m ABC>", "", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("<mono ABC>", "", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("<m <protected ABC> abc>", "", Some(vec![FormattedTextElement::Protected { content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ABC".into() }] } }, FormattedTextElement::Phrase {phrase: " abc".into() }]))]
    fn test_parse_mono(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<FormattedTextElement>>,
    ) {
        let res = parse_mono(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(elements) => {
                assert!(res.is_ok());
                assert_eq!(
                    FormattedTextElement::Mono {
                        content: FormattedText { elements }
                    },
                    res.unwrap()
                );
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <path ABC>", "abc <path ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("<path ABC abc>", "<path ABC abc>", None)]
    #[case("<path <i ABC>>", "<path <i ABC>>", None)]
    #[case("<path ABC>", "", Some("ABC"))]
    #[case("\t\n  <path ABC> abc", " abc", Some("ABC"))]
    fn test_parse_path_subtag(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<&str>,
    ) {
        let res = parse_path_subtag(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(path) => {
                assert!(res.is_ok());
                assert_eq!(path, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <tag1 ABC>", "abc <tag1 ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag1 ABC>", "<tag1 ABC>", None)]
    #[case("<tag1 https://igem.org/>", "", Some(("tag1".into(), "https://igem.org/".into())))]
    #[case("\t\n  <tag1 https://igem.org/> abc", " abc", Some(("tag1".into(), "https://igem.org/".into())))]
    #[case("<tag1 https://2025.igem.wiki/aachen/>", "", Some(("tag1".into(), "https://2025.igem.wiki/aachen/".into())))]
    #[case("<tag1 https://en.wikipedia.org/wiki/International_Genetically_Engineered_Machine#Overgraduate_Division>", "", Some(("tag1".into(), "https://en.wikipedia.org/wiki/International_Genetically_Engineered_Machine#Overgraduate_Division".into())))]
    fn test_parse_url_tag(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<(Word, Url)>,
    ) {
        let res = parse_url_tag(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(tag) => {
                assert!(res.is_ok());
                assert_eq!(tag, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <url ABC>", "abc <url ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("<url ABC abc>", "<url ABC abc>", None)]
    #[case("<url <i ABC>>", "<url <i ABC>>", None)]
    #[case("<url ABC>", "<url ABC>", None)]
    #[case("\t\n  <url ABC> abc", "\t\n  <url ABC> abc", None)]
    #[case("<url https://igem.org/>", "", Some("https://igem.org/"))]
    #[case("\t\n  <url https://igem.org/> abc", " abc", Some("https://igem.org/"))]
    fn test_parse_url_subtag(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<&str>,
    ) {
        let res = parse_url_subtag(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(url) => {
                assert!(res.is_ok());
                assert_eq!(url, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <content ABC>", "abc <content ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("<content ABC>", "", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("\t\n  <content ABC> abc", " abc", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("<content <i ABC> abc>", "", Some(vec![FormattedTextElement::Italic { content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ABC".into() }] } }, FormattedTextElement::Phrase { phrase: " abc".into() }]))]
    fn test_parse_content_subtag(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<FormattedTextElement>>,
    ) {
        let res = parse_content_subtag(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(elements) => {
                assert!(res.is_ok());
                assert_eq!(FormattedText { elements }, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case(
        "abc <l <path /ABC> <content ABC Page>>",
        "abc <l <path /ABC> <content ABC Page>>",
        None
    )]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case(
        "<tag <path /ABC> <content ABC Page>>",
        "<tag <path /ABC> <content ABC Page>>",
        None
    )]
    #[case(
        "\t\n  <l <path /ABC> <content ABC Page>> abc",
        "\t\n  <l <path /ABC> <content ABC Page>> abc",
        None
    )]
    #[case("<l <path /ABC> <content ABC Page>>", "", Some(FormattedTextElement::InternalLink { path: "/ABC".into(), content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ABC Page".into() }] } }))]
    #[case("<link <path /ABC> <content ABC Page>>", "", Some(FormattedTextElement::InternalLink { path: "/ABC".into(), content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ABC Page".into() }] } }))]
    #[case("<l <path /ABC> <content <i ABC> Page>>", "", Some(FormattedTextElement::InternalLink { path: "/ABC".into(), content: FormattedText { elements: vec![FormattedTextElement::Italic { content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ABC".into() }] } }, FormattedTextElement::Phrase { phrase: " Page".into() }] } }))]
    fn test_parse_internal_link(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<FormattedTextElement>,
    ) {
        let res = parse_internal_link(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(link) => {
                assert!(res.is_ok());
                assert_eq!(link, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case(
        "abc <el <url https://igem.org/> <content ABC Page>>",
        "abc <el <url https://igem.org/> <content ABC Page>>",
        None
    )]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case(
        "<tag <url https://igem.org/> <content ABC Page>>",
        "<tag <url https://igem.org/> <content ABC Page>>",
        None
    )]
    #[case(
        "\t\n  <el <url https://igem.org/> <content ABC Page>> abc",
        "\t\n  <el <url https://igem.org/> <content ABC Page>> abc",
        None
    )]
    #[case("<el <url https://igem.org/> <content ABC Page>>", "", Some(FormattedTextElement::ExternalLink { url: "https://igem.org/".into(), content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ABC Page".into() }] } }))]
    #[case("<elink <url https://igem.org/> <content ABC Page>>", "", Some(FormattedTextElement::ExternalLink { url: "https://igem.org/".into(), content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ABC Page".into() }] } }))]
    #[case("<el <url https://igem.org/> <content <i ABC> Page>>", "", Some(FormattedTextElement::ExternalLink { url: "https://igem.org/".into(), content: FormattedText { elements: vec![FormattedTextElement::Italic { content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ABC".into() }] } }, FormattedTextElement::Phrase { phrase: " Page".into() }] } }))]
    fn test_parse_external_link(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<FormattedTextElement>,
    ) {
        let res = parse_external_link(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(link) => {
                assert!(res.is_ok());
                assert_eq!(link, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <doi ABC>", "abc <doi ABC>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("\t\n  <doi ABC> abc", "\t\n  <doi ABC> abc", None)]
    #[case("<doi ABC>", "", Some("ABC"))]
    #[case("<doiref ABC>", "", Some("ABC"))]
    fn test_parse_doi_reference(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<&str>,
    ) {
        let res = parse_doi_reference(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(doi) => {
                assert!(res.is_ok());
                assert_eq!(Reference::Doi { doi: doi.into() }, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <isbn ABC>", "abc <isbn ABC>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("\t\n  <isbn ABC> abc", "\t\n  <isbn ABC> abc", None)]
    #[case("<isbn ABC>", "", Some("ABC"))]
    #[case("<isbnref ABC>", "", Some("ABC"))]
    fn test_parse_isbn_reference(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<&str>,
    ) {
        let res = parse_isbn_reference(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(isbn) => {
                assert!(res.is_ok());
                assert_eq!(Reference::Isbn { isbn: isbn.into() }, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <author ABC>", "abc <author ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("<author <i ABC> abc>", "<author <i ABC> abc>", None)]
    #[case("<author ABC>", "", Some("ABC".into()))]
    #[case("\t\n  <author ABC> abc", " abc", Some("ABC".into()))]
    #[case("<author ABC abc>", "", Some("ABC abc".into()))]
    fn test_parse_simple_author_subtag(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<SimpleText>,
    ) {
        let res = parse_simple_author_subtag(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(text) => {
                assert!(res.is_ok());
                assert_eq!(text, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <title ABC>", "abc <title ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("<title <i ABC> abc>", "<title <i ABC> abc>", None)]
    #[case("<title ABC>", "", Some("ABC".into()))]
    #[case("\t\n  <title ABC> abc", " abc", Some("ABC".into()))]
    #[case("<title ABC abc>", "", Some("ABC abc".into()))]
    fn test_parse_simple_title_subtag(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<SimpleText>,
    ) {
        let res = parse_simple_title_subtag(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(text) => {
                assert!(res.is_ok());
                assert_eq!(text, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <title ABC>", "abc <title ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("<title ABC>", "", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("\t\n  <title ABC> abc", " abc", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("<title ABC <i abc>>", "", Some(vec![FormattedTextElement::Phrase { phrase: "ABC ".into() }, FormattedTextElement::Italic { content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] } }]))]
    fn test_parse_formatted_title_subtag(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<FormattedTextElement>>,
    ) {
        let res = parse_formatted_title_subtag(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(elements) => {
                assert!(res.is_ok());
                assert_eq!(FormattedText { elements }, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case(
        "<web <title ABC> <url https://igem.org/>>",
        "<web <title ABC> <url https://igem.org/>>",
        None
    )]
    #[case(
        "<web <author def> <url https://igem.org/>>",
        "<web <author def> <url https://igem.org/>>",
        None
    )]
    #[case(
        "<web <author def> <title ABC> >",
        "<web <author def> <title ABC> >",
        None
    )]
    #[case(
        "abc <web <author def> <title ABC> <url https://igem.org/>>",
        "abc <web <author def> <title ABC> <url https://igem.org/>>",
        None
    )]
    #[case(
        "<tag <author def> <title ABC> <url https://igem.org/>>",
        "<tag <author def> <title ABC> <url https://igem.org/>>",
        None
    )]
    #[case(
        "\t\n  <web <author def> <title ABC> <url https://igem.org/>> abc",
        "\t\n  <web <author def> <title ABC> <url https://igem.org/>> abc",
        None
    )]
    #[case("<web <author def> <title ABC> <url https://igem.org/>>", "", Some(Reference::Web { author: "def".into(), title: "ABC".into(), url: "https://igem.org/".into() }))]
    #[case("<webref <author def> <title ABC> <url https://igem.org/>>", "", Some(Reference::Web { author: "def".into(), title: "ABC".into(), url: "https://igem.org/".into() }))]
    fn test_parse_web_reference(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Reference>,
    ) {
        let res = parse_web_reference(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(reference) => {
                assert!(res.is_ok());
                assert_eq!(reference, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <refs <doi ABC>>", "abc <refs <doi ABC>>", None)]
    #[case("<tag <doi ABC>>", "<tag <doi ABC>>", None)]
    #[case("\t\n  <refs <doi ABC>> abc", "\t\n  <refs <doi ABC>> abc", None)]
    #[case("<refs <doi ABC>>", "", Some(vec![Reference::Doi { doi: "ABC".into() }]))]
    #[case("<references <doi ABC>>", "", Some(vec![Reference::Doi { doi: "ABC".into() }]))]
    #[case("<refs <doi ABC> <isbn def> <web <author def> <title ABC> <url https://igem.org/>>>", "", Some(vec![Reference::Doi { doi: "ABC".into() }, Reference::Isbn { isbn: "def".into() }, Reference::Web { author: "def".into(), title: "ABC".into(), url: "https://igem.org/".into() }]))]
    fn test_parse_references(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<Reference>>,
    ) {
        let res = parse_references(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(references) => {
                assert!(res.is_ok());
                assert_eq!(
                    FormattedTextElement::References { references },
                    res.unwrap()
                );
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case(
        "<tag <page ABC> <content ABC Page>>",
        "<tag <page ABC> <content ABC Page>>",
        None
    )]
    #[case("abc def", "", Some(vec![FormattedTextElement::Phrase { phrase: "abc def".into() }]))]
    #[case("abc \n def", "", Some(vec![FormattedTextElement::Phrase { phrase: "abc def".into() }]))]
    #[case("abc \n \n def", "", Some(vec![FormattedTextElement::Phrase { phrase: "abc".into() }, FormattedTextElement::Break, FormattedTextElement::Phrase { phrase: "def".into() }]))]
    #[case("abc\n\n\ndef", "\n\n\ndef", Some(vec![FormattedTextElement::Phrase { phrase: "abc".into() }]))]
    #[case("abc <tag def>", "<tag def>", Some(vec![FormattedTextElement::Phrase { phrase: "abc".into() }]))]
    #[case("Hello World! \\\\_/

<protected This won't break :)>
<italic italic :O>
<bold So bold!>
<mono Looks like code! Isn't code!>  
<link <path /ABC> <content Link to ABC>>\t
<elink <url https://igem.org/> <content Link to iGEM>>

And <italic this <bold is a >more> <mono <elink <url https://2025.igem.wiki/aachen/> <content complex structure>>>!
  
    ", "", Some(vec![
    FormattedTextElement::Phrase {
        phrase: "Hello World! \\_/".into()
    },
    FormattedTextElement::Break,
    FormattedTextElement::Protected {
        content: FormattedText {
            elements: vec![
                FormattedTextElement::Phrase {
                    phrase: "This won't break :)".into()
                },
            ],
        },
    },
    FormattedTextElement::Phrase {
        phrase: " ".into()
    },
    FormattedTextElement::Italic {
        content: FormattedText {
            elements: vec![
                FormattedTextElement::Phrase {
                    phrase: "italic :O".into()
                },
            ],
        },
    },
    FormattedTextElement::Phrase {
        phrase: " ".into()
    },
    FormattedTextElement::Bold {
        content: FormattedText {
            elements: vec![
                FormattedTextElement::Phrase {
                    phrase: "So bold!".into()
                },
            ],
        },
    },
    FormattedTextElement::Phrase {
        phrase: " ".into()
    },
    FormattedTextElement::Mono {
        content: FormattedText {
            elements: vec![
                FormattedTextElement::Phrase {
                    phrase: "Looks like code! Isn't code!".into()
                },
            ],
        },
    },
    FormattedTextElement::Phrase {
        phrase: " ".into()
    },
    FormattedTextElement::InternalLink {
        path: "/ABC".into(),
        content: FormattedText {
            elements: vec![
                FormattedTextElement::Phrase {
                    phrase: "Link to ABC".into()
                },
            ],
        },
    },
    FormattedTextElement::Phrase {
        phrase: " ".into()
    },
    FormattedTextElement::ExternalLink {
        url: "https://igem.org/".into(),
        content: FormattedText {
            elements: vec![
                FormattedTextElement::Phrase {
                    phrase: "Link to iGEM".into()
                },
            ],
        },
    },
    FormattedTextElement::Break,
    FormattedTextElement::Phrase {
        phrase: "And ".into()
    },
    FormattedTextElement::Italic {
        content: FormattedText {
            elements: vec![
                FormattedTextElement::Phrase {
                    phrase: "this ".into(),
                },
                FormattedTextElement::Bold {
                    content: FormattedText {
                        elements: vec![
                            FormattedTextElement::Phrase {
                                phrase: "is a".into()
                            },
                        ],
                    },
                },
                FormattedTextElement::Phrase {
                    phrase: "more".into(),
                },
            ],
        },
    },
    FormattedTextElement::Phrase {
        phrase: " ".into()
    },
    FormattedTextElement::Mono {
        content: FormattedText {
            elements: vec![FormattedTextElement::ExternalLink {
                url: "https://2025.igem.wiki/aachen/".into(),
                content: FormattedText {
                    elements: vec![
                        FormattedTextElement::Phrase {
                            phrase: "complex structure".into(),
                        },
                    ],
                },
            }],
        },
    },
    FormattedTextElement::Phrase {
        phrase: "!".into()
    },
    ]))]
    fn test_parse_formatted_text(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<FormattedTextElement>>,
    ) {
        let res = parse_formatted_text(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(elements) => {
                assert!(res.is_ok());
                assert_eq!(FormattedText { elements }, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("abc", "abc", None)]
    #[case("<section >", "<section >", None)]
    #[case("<section abc>", "", Some(vec![FormattedTextElement::Phrase { phrase: "abc".into() }]))]
    #[case("<sec abc>", "", Some(vec![FormattedTextElement::Phrase { phrase: "abc".into() }]))]
    #[case("  <sec abc <i def>> ghi", " ghi", Some(vec![FormattedTextElement::Phrase { phrase: "abc ".into() }, FormattedTextElement::Italic { content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "def".into() }] } }]))]
    fn test_parse_section(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<FormattedTextElement>>,
    ) {
        let res = parse_section(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(elements) => {
                assert!(res.is_ok());
                assert_eq!(
                    BodyElement::Section {
                        title: FormattedText { elements },
                        id: None
                    },
                    res.unwrap()
                );
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("abc", "abc", None)]
    #[case("<subsection >", "<subsection >", None)]
    #[case("<subsection abc>", "", Some(vec![FormattedTextElement::Phrase { phrase: "abc".into() }]))]
    #[case("<subsec abc>", "", Some(vec![FormattedTextElement::Phrase { phrase: "abc".into() }]))]
    #[case("  <subsec abc <i def>> ghi", " ghi", Some(vec![FormattedTextElement::Phrase { phrase: "abc ".into() }, FormattedTextElement::Italic { content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "def".into() }] } }]))]
    fn test_parse_subsection(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<FormattedTextElement>>,
    ) {
        let res = parse_subsection(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(elements) => {
                assert!(res.is_ok());
                assert_eq!(
                    BodyElement::SubSection {
                        title: FormattedText { elements },
                        id: None
                    },
                    res.unwrap()
                );
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("abc", "abc", None)]
    #[case("<subsubsection >", "<subsubsection >", None)]
    #[case("<subsubsection abc>", "", Some(vec![FormattedTextElement::Phrase { phrase: "abc".into() }]))]
    #[case("<subsubsec abc>", "", Some(vec![FormattedTextElement::Phrase { phrase: "abc".into() }]))]
    #[case("  <subsubsec abc <i def>> ghi", " ghi", Some(vec![FormattedTextElement::Phrase { phrase: "abc ".into() }, FormattedTextElement::Italic { content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "def".into() }] } }]))]
    fn test_parse_subsubsection(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<FormattedTextElement>>,
    ) {
        let res = parse_subsubsection(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(elements) => {
                assert!(res.is_ok());
                assert_eq!(
                    BodyElement::SubSubSection {
                        title: FormattedText { elements },
                        id: None
                    },
                    res.unwrap()
                );
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", false)]
    #[case(" ", " ", false)]
    #[case("\n", "\n", false)]
    #[case("  \n ", "  \n ", false)]
    #[case("\n\n", "\n\n", false)]
    #[case("\t \n\n   \n", "", true)]
    #[case("abc \n\n", "abc \n\n", false)]
    #[case("\n\n abc \n\n abc", "\n\n abc \n\n abc", false)]
    #[case("\n\n\n", "", true)]
    #[case("\n\n\n\n\n", "", true)]
    #[case("\t \n\n\n   \n", "", true)]
    #[case("abc \n\n\n", "abc \n\n\n", false)]
    #[case("\n\n\n abc \n\n\n abc", " abc \n\n\n abc", true)]
    fn test_parse_paragraph(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] found_space: bool,
    ) {
        let res = parse_paragraph(&mut input);

        assert_eq!(found_space, res.is_ok());
        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", "", Some(" "))]
    #[case("  abc", "", Some("  abc"))]
    #[case("abc", "", Some("abc"))]
    #[case("abc  abc", "", Some("abc  abc"))]
    #[case("<abc", "<abc", None)]
    #[case(">abc", ">abc", None)]
    #[case("\\abc", "\\abc", None)]
    #[case("\nabc", "", Some("\nabc"))]
    #[case("<abc", "<abc", None)]
    #[case(">abc", ">abc", None)]
    #[case("|abc", "|abc", None)]
    #[case("\"'.?abc!", "", Some("\"'.?abc!"))]
    fn test_parse_text(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<&str>,
    ) {
        let res = parse_text(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(word) => {
                assert!(res.is_ok());
                assert_eq!(word, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", "", Some(" "))]
    #[case("  abc", "", Some("  abc"))]
    #[case("abc", "", Some("abc"))]
    #[case("abc  abc", "", Some("abc  abc"))]
    #[case("<abc", "<abc", None)]
    #[case(">abc", ">abc", None)]
    #[case("\\abc", "\\abc", None)]
    #[case("\nabc", "", Some("\nabc"))]
    #[case("\"'.?abc!", "", Some("\"'.?abc!"))]
    #[case("\\<abc", "", Some("<abc"))]
    #[case("\\>abc", "", Some(">abc"))]
    #[case("\\\\abc", "", Some("\\abc"))]
    #[case("abc\\> DEF", "", Some("abc> DEF"))]
    fn test_parse_escaped_text(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<&str>,
    ) {
        let res = parse_escaped_text(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(text) => {
                assert!(res.is_ok());
                assert_eq!(text, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <mb ABC>", "abc <mb ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("<mb \n\t>", "<mb \n\t>", None)]
    #[case("<mb ABC abc>", "", Some("ABC abc"))]
    #[case("<monoblock ABC abc>", "", Some("ABC abc"))]
    #[case("<mb ABC>", "", Some("ABC"))]
    #[case("\t\n  <mb ABC> abc", " abc", Some("ABC"))]
    #[case("<mb abc \t \n def \n\nghi\n  >", "", Some("abc \t \n def \n\nghi"))]
    fn test_parse_mono_block(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<&str>,
    ) {
        let res = parse_mono_block(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(text) => {
                assert!(res.is_ok());
                assert_eq!(BodyElement::MonoBlock { text: text.into() }, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <e ABC>", "abc <e ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("<e \n\t>", "<e \n\t>", None)]
    #[case("<e ABC abc>", "", Some(vec![FormattedTextElement::Phrase { phrase: "ABC abc".into() }]))]
    #[case("<entry ABC abc>", "", Some(vec![FormattedTextElement::Phrase { phrase: "ABC abc".into() }]))]
    #[case("<e ABC>", "", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("\t\n  <e ABC> abc", " abc", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("<e abc \t \n <i def> \n\nghi\n  >", "", Some(vec![FormattedTextElement::Phrase { phrase: "abc ".into() }, FormattedTextElement::Italic { content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "def".into() }] } }, FormattedTextElement::Break, FormattedTextElement::Phrase { phrase: "ghi".into() }]))]
    fn test_parse_entry_subtag(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<FormattedTextElement>>,
    ) {
        let res = parse_entry_subtag(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(elements) => {
                assert!(res.is_ok());
                assert_eq!(FormattedText { elements }, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <list <e abc>>", "abc <list <e abc>>", None)]
    #[case("<list \n\t>", "<list \n\t>", None)]
    #[case("<list <e abc>>", "", Some(vec![FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] }]))]
    #[case("<listing <e abc>>", "", Some(vec![FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] }]))]
    #[case("<list <e abc><e def>  \n\t<e ghi>>", "", Some(vec![FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] }, FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "def".into() }] }, FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ghi".into() }] }]))]
    fn test_parse_listing(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<FormattedText>>,
    ) {
        let res = parse_listing(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(entries) => {
                assert!(res.is_ok());
                assert_eq!(FormattedTextElement::Listing { entries }, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <enum <e abc>>", "abc <enum <e abc>>", None)]
    #[case("<enum \n\t>", "<enum \n\t>", None)]
    #[case("<enum <e abc>>", "", Some(vec![FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] }]))]
    #[case("<enumeration <e abc>>", "", Some(vec![FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] }]))]
    #[case("<enum <e abc><e def>  \n\t<e ghi>>", "", Some(vec![FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] }, FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "def".into() }] }, FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ghi".into() }] }]))]
    fn test_parse_enumeration(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<FormattedText>>,
    ) {
        let res = parse_enumeration(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(entries) => {
                assert!(res.is_ok());
                assert_eq!(FormattedTextElement::Enumeration { entries }, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <row abc>", "abc <row abc>", None)]
    #[case("<row \n\t>", "", Some(vec![None]))]
    #[case("<row abc>", "", Some(vec![Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] })]))]
    #[case("<row abc|def  \n\t| ghi>", "", Some(vec![Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] }), Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "def".into() }] }), Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ghi".into() }] })]))]
    #[case("<row abc| | ghi>", "", Some(vec![Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] }), None, Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ghi".into() }] })]))]
    fn test_parse_row_subtag(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<Option<FormattedText>>>,
    ) {
        let res = parse_row_subtag(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(fields) => {
                assert!(res.is_ok());
                assert_eq!(fields, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <tab <row abc>>", "abc <tab <row abc>>", None)]
    #[case("<tab \n\t>", "<tab \n\t>", None)]
    #[case("<tab <row abc>>", "", Some(vec![vec![Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] })]]))]
    #[case("<table <row abc>>", "", Some(vec![vec![Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] })]]))]
    #[case("<tab <row abc|def  \n\t| ghi> \n <row a | | c>>", "", Some(vec![vec![Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] }), Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "def".into() }] }), Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ghi".into() }] })], vec![Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "a".into() }] }), None, Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "c".into() }] })]]))]
    fn test_parse_table(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<Vec<Option<FormattedText>>>>,
    ) {
        let res = parse_table(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(fields) => {
                assert!(res.is_ok());
                assert_eq!(
                    BodyElement::Table {
                        fields,
                        caption: None
                    },
                    res.unwrap()
                );
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <caption ABC>", "abc <caption ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("<caption ABC>", "", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("\t\n  <caption ABC> abc", " abc", Some(vec![FormattedTextElement::Phrase { phrase: "ABC".into() }]))]
    #[case("<caption <i ABC> abc>", "", Some(vec![FormattedTextElement::Italic { content: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "ABC".into() }] } }, FormattedTextElement::Phrase { phrase: " abc".into() }]))]
    fn test_parse_caption_subtag(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<FormattedTextElement>>,
    ) {
        let res = parse_caption_subtag(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(elements) => {
                assert!(res.is_ok());
                assert_eq!(FormattedText { elements }, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case("  \n ", "  \n ", None)]
    #[case("\n\n", "\n\n", None)]
    #[case("\t \n\n   \n", "\t \n\n   \n", None)]
    #[case("abc <alt ABC>", "abc <alt ABC>", None)]
    #[case("<tag1 <tag2 ABC>>", "<tag1 <tag2 ABC>>", None)]
    #[case("<tag ABC>", "<tag ABC>", None)]
    #[case("<alt <i ABC> abc>", "<alt <i ABC> abc>", None)]
    #[case("<alt ABC>", "", Some("ABC".into()))]
    #[case("\t\n  <alt ABC> abc", " abc", Some("ABC".into()))]
    #[case("<alt ABC abc>", "", Some("ABC abc".into()))]
    fn test_parse_alt_subtag(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<SimpleText>,
    ) {
        let res = parse_alt_subtag(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(text) => {
                assert!(res.is_ok());
                assert_eq!(text, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case(
        "abc <img <url https://igem.org/>>",
        "abc <img <url https://igem.org/>>",
        None
    )]
    #[case("<img ABC>", "<img ABC>", None)]
    #[case("<img <url https://igem.org/>>", "", Some(Image { url: "https://igem.org/".into(), caption: None, alt: None, max_width: None, float: None }))]
    #[case("<image <url https://igem.org/>>", "", Some(Image { url: "https://igem.org/".into(), caption: None, alt: None, max_width: None, float: None }))]
    #[case("\t\n  <img <url https://igem.org/> <caption Hello World> <alt Hello>> abc", " abc", Some(Image { url: "https://igem.org/".into(), caption: Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "Hello World".into() }] }), alt: Some("Hello".into()), max_width: None, float: None }))]
    fn test_parse_image(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Image>,
    ) {
        let res = parse_image(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(img) => {
                assert!(res.is_ok());
                assert_eq!(img, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case(
        "abc <vid <url https://igem.org/>>",
        "abc <vid <url https://igem.org/>>",
        None
    )]
    #[case("<vid ABC>", "<vid ABC>", None)]
    #[case("<vid <url https://igem.org/> <ratio 16/9>>", "", Some(Graphic::Video { url: "https://igem.org/".into(), aspect_ratio: "16/9".into(), caption: None, alt: None }))]
    #[case("<video <url https://igem.org/> <ratio 16/9>>", "", Some(Graphic::Video { url: "https://igem.org/".into(), aspect_ratio: "16/9".into(), caption: None, alt: None }))]
    #[case("\t\n  <vid <url https://igem.org/> <ratio 4 / 3> <caption Hello World> <alt Hello>> abc", " abc", Some(Graphic::Video { url: "https://igem.org/".into(), aspect_ratio: "4 / 3".into(), caption: Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "Hello World".into() }] }), alt: Some("Hello".into()) }))]
    fn test_parse_video(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Graphic>,
    ) {
        let res = parse_video(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(img) => {
                assert!(res.is_ok());
                assert_eq!(img, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case(
        "abc <plot <url https://igem.org/>>",
        "abc <plot <url https://igem.org/>>",
        None
    )]
    #[case("<plot ABC>", "<plot ABC>", None)]
    #[case("<plot <path test.html> <ratio 16/9>>", "", Some(Graphic::Plot { file_path: "test.html".into(), aspect_ratio: "16/9".into(), caption: None, alt: None }))]
    #[case("\t\n  <plot <path test.html> <ratio 4 / 3> <caption Hello World> <alt Hello>> abc", " abc", Some(Graphic::Plot { file_path: "test.html".into(), aspect_ratio: "4 / 3".into(), caption: Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "Hello World".into() }] }), alt: Some("Hello".into()) }))]
    fn test_parse_plot(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Graphic>,
    ) {
        let res = parse_plot(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(img) => {
                assert!(res.is_ok());
                assert_eq!(img, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("\n", "\n", None)]
    #[case(
        "abc <img <url https://igem.org/>>",
        "abc <img <url https://igem.org/>>",
        None
    )]
    #[case("<img ABC>", "<img ABC>", None)]
    #[case("<img <url https://igem.org/>>", "", Some(Graphic::Image(Image { url: "https://igem.org/".into(), caption: None, alt: None, max_width: None, float: None })))]
    #[case("<image <url https://igem.org/>>", "", Some(Graphic::Image(Image { url: "https://igem.org/".into(), caption: None, alt: None, max_width: None, float: None })))]
    #[case("\t\n  <img <url https://igem.org/> <caption Hello World> <alt Hello>> abc", " abc", Some(Graphic::Image(Image { url: "https://igem.org/".into(), caption: Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "Hello World".into() }] }), alt: Some("Hello".into()), max_width: None, float: None })))]
    #[case(
        "abc <plot <url https://igem.org/>>",
        "abc <plot <url https://igem.org/>>",
        None
    )]
    #[case("<vid ABC>", "<vid ABC>", None)]
    #[case("<vid <url https://igem.org/> <ratio 16/9>>", "", Some(Graphic::Video { url: "https://igem.org/".into(), aspect_ratio: "16/9".into(), caption: None, alt: None }))]
    #[case("<video <url https://igem.org/> <ratio 16/9>>", "", Some(Graphic::Video { url: "https://igem.org/".into(), aspect_ratio: "16/9".into(), caption: None, alt: None }))]
    #[case("\t\n  <vid <url https://igem.org/> <ratio 4 / 3> <caption Hello World> <alt Hello>> abc", " abc", Some(Graphic::Video { url: "https://igem.org/".into(), aspect_ratio: "4 / 3".into(), caption: Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "Hello World".into() }] }), alt: Some("Hello".into()) }))]
    #[case(
        "abc <vid <url https://igem.org/>>",
        "abc <vid <url https://igem.org/>>",
        None
    )]
    #[case("<plot ABC>", "<plot ABC>", None)]
    #[case("<plot <path test.html> <ratio 16/9>>", "", Some(Graphic::Plot { file_path: "test.html".into(), aspect_ratio: "16/9".into(), caption: None, alt: None }))]
    #[case("\t\n  <plot <path test.html> <ratio 4 / 3> <caption Hello World> <alt Hello>> abc", " abc", Some(Graphic::Plot { file_path: "test.html".into(), aspect_ratio: "4 / 3".into(), caption: Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "Hello World".into() }] }), alt: Some("Hello".into()) }))]
    fn test_parse_graphic(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Graphic>,
    ) {
        let res = parse_graphic(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(graphic) => {
                assert!(res.is_ok());
                assert_eq!(graphic, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("<matrix <img <url https://igem.org/>>>", "", Some(vec![Graphic::Image(Image { url: "https://igem.org/".into(), caption: None, alt: None, max_width: None, float: None })]))]
    #[case("<matrix <img <url https://igem.org/>> <plot <path test.html> <ratio 4 / 3> <caption Hello World> <alt Hello>>>", "", Some(vec![Graphic::Image(Image { url: "https://igem.org/".into(), caption: None, alt: None, max_width: None, float: None }), Graphic::Plot { file_path: "test.html".into(), aspect_ratio: "4 / 3".into(), caption: Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "Hello World".into() }] }), alt: Some("Hello".into()) }]))]
    fn test_parse_graphics_matrix(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<Graphic>>,
    ) {
        let res = parse_graphics_matrix(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(graphics) => {
                assert!(res.is_ok());
                assert_eq!(BodyElement::GraphicsMatrix { graphics }, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("<slider <img <url https://igem.org/>>>", "", Some(vec![Graphic::Image(Image { url: "https://igem.org/".into(), caption: None, alt: None, max_width: None, float: None })]))]
    #[case("<slider <img <url https://igem.org/>> <plot <path test.html> <ratio 4 / 3> <caption Hello World> <alt Hello>>>", "", Some(vec![Graphic::Image(Image { url: "https://igem.org/".into(), caption: None, alt: None, max_width: None, float: None }), Graphic::Plot { file_path: "test.html".into(), aspect_ratio: "4 / 3".into(), caption: Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "Hello World".into() }] }), alt: Some("Hello".into()) }]))]
    fn test_parse_graphics_slider(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Vec<Graphic>>,
    ) {
        let res = parse_graphics_slider(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(graphics) => {
                assert!(res.is_ok());
                assert_eq!(BodyElement::GraphicsSlider { graphics }, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }

    #[rstest]
    #[case("", "", None)]
    #[case(" ", " ", None)]
    #[case("<header <title abc>>", "", Some(Header { title: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] }, subtitle: None, image: None, parents: Vec::new() }))]
    #[case("<header <title abc> <subtitle def> <img https://igem.org/>>", "", Some(Header { title: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] }, subtitle: Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "def".into() }] }), image: Some("https://igem.org/".into()), parents: Vec::new() }))]
    #[case("<header <title abc> <image https://igem.org/>>", "", Some(Header { title: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] }, subtitle: None, image: Some("https://igem.org/".into()), parents: Vec::new() }))]
    #[case("<header <title abc> <subtitle def> >", "", Some(Header { title: FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "abc".into() }] }, subtitle: Some(FormattedText { elements: vec![FormattedTextElement::Phrase { phrase: "def".into() }] }), image: None, parents: Vec::new() }))]
    #[case(
        "<header <subtitle def> <img https://igem.org/>>",
        "<header <subtitle def> <img https://igem.org/>>",
        None
    )]
    fn test_parse_header(
        #[case] mut input: &str,
        #[case] remainder: &str,
        #[case] expected: Option<Header>,
    ) {
        let res = parse_header(&mut input);

        match expected {
            None => assert!(res.is_err()),
            Some(header) => {
                assert!(res.is_ok());
                assert_eq!(header, res.unwrap());
            }
        }

        assert_eq!(remainder, input);
    }
}
