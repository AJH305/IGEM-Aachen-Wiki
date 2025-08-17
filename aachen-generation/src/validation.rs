use crate::extensions::StrExtensions;
use crate::generate_pages_helpers::HandmadeWebPage;
use crate::ir::{BodyElement, FormattedText, FormattedTextElement, Graphic, Image, WebPage};
use crate::parents::process_parents;
use crate::plots::process_plots;
use crate::references::process_references;
use std::collections::{HashMap, HashSet, VecDeque};

const STANDARD_PAGES: [&str; 7] = [
    "/",                // Home
    "/attributions",    // Bronze #2 - Project Attributions
    "/description",     // Bronze #3 - Project Description
    "/contribution",    // Bronze #4 - Contribution
    "/engineering",     // Silver #1 - Engineering Success
    "/human-practices", // Silver #2 - Human Practices & Best Integrated Human Practices
    "/plant",           // Best Plant Synthetic Biology
];

const IMAGE_BASE_URL: &str = "https://static.igem.wiki/teams/5088/";
const VIDEO_BASE_URL: &str = "https://video.igem.org/videos/embed/";

pub(crate) fn process_validate_pages(pages: &mut [WebPage], handmade_pages: &[HandmadeWebPage]) {
    let invalid_paths = validate_paths(pages, handmade_pages);
    let missing_standard_pages = validate_standard_pages(pages, handmade_pages);
    let invalid_links = validate_internal_links(pages, handmade_pages);
    let invalid_images = validate_images(pages);
    let invalid_videos = validate_videos(pages);
    let invalid_plots = process_plots(pages);
    let invalid_references = process_references(pages);
    let invalid_parents = process_parents(pages, handmade_pages);

    let has_fatal_issues = invalid_paths.is_err()
        || missing_standard_pages.is_err()
        || invalid_images.is_err()
        || invalid_videos.is_err()
        || invalid_plots.is_err()
        || invalid_references.is_err();

    let has_warning_issues = invalid_links.is_err() || invalid_parents.is_err();

    let mut problems = String::new();

    if let Err(invalid_paths) = invalid_paths {
        problems += "\n\n\nThe following paths are not valid:";
        for invalid_path in invalid_paths {
            problems += &format!("\n- [{invalid_path}]");
        }
    }

    if let Err(missing_standard_pages) = missing_standard_pages {
        problems += "\n\n\nThe following standard pages are missing:";
        for missing_standard_page in missing_standard_pages {
            problems += &format!("\n- [{missing_standard_page}]");
        }
    }

    if let Err(invalid_links) = invalid_links {
        problems += "\n\n\nThe following internal links do not point to an existing page:";
        for (page, invalid_links) in invalid_links {
            problems += &format!("\n\n- [{page}]:");
            for invalid_link in invalid_links {
                problems += &format!("\n-- [{invalid_link}]");
            }
        }
    }

    if let Err(invalid_images) = invalid_images {
        problems +=
            &format!("\n\n\nThe following image URLs do not start with [{IMAGE_BASE_URL}]:");
        for (page, invalid_images) in invalid_images {
            problems += &format!("\n\n- [{page}]:");
            for invalid_image in invalid_images {
                problems += &format!("\n-- [{invalid_image}]");
            }
        }
    }

    if let Err(invalid_videos) = invalid_videos {
        problems +=
            &format!("\n\n\nThe following video URLs either do not start with [{VIDEO_BASE_URL}] or their aspect ratios are invalid:");
        for (page, invalid_videos) in invalid_videos {
            problems += &format!("\n\n- [{page}]:");
            for invalid_video in invalid_videos {
                problems += &format!("\n-- [{invalid_video}]");
            }
        }
    }

    if let Err(invalid_plots) = invalid_plots {
        problems += "\n\n\nThe following plots and aspect ratios are invalid:";
        for (page, invalid_plots) in invalid_plots {
            problems += &format!("\n\n- [{page}]:");
            for invalid_plot in invalid_plots {
                problems += &format!("\n-- [{invalid_plot}]");
            }
        }
    }

    if let Err(invalid_references) = invalid_references {
        problems += "\n\n\nThe following references could not be processed:";
        for (page, invalid_reference) in invalid_references {
            problems += &format!("\n\n- [{page}]:");
            for invalid_video in invalid_reference {
                problems += &format!("\n-- [{invalid_video}]");
            }
        }
    }

    if let Err(invalid_parents) = invalid_parents {
        problems +=
            "\n\n\nThe following parent links do not point to an existing page or lead to a loop:";
        for (page, invalid_parent) in invalid_parents {
            problems += &format!("\n\n- [{page}]: [{invalid_parent}]");
        }
    }

    if has_fatal_issues {
        panic!("The following fatal issues have been identified with the current pages:{problems}");
    } else if has_warning_issues {
        println!(
            "The following warning issues have been identified with the current pages:{problems}"
        );
    } else {
        println!("All pages appear to meet the requirements.");
    }
}

fn validate_paths(
    pages: &[WebPage],
    handmade_pages: &[HandmadeWebPage],
) -> Result<(), Vec<String>> {
    let invalid_paths: Vec<String> = pages
        .iter()
        .map(|page| &page.path)
        .chain(handmade_pages.iter().map(|page| &page.path))
        .filter(|&path| !path.as_str().is_valid_path())
        .cloned()
        .collect();

    if invalid_paths.is_empty() {
        Ok(())
    } else {
        Err(invalid_paths)
    }
}

fn validate_standard_pages(
    pages: &[WebPage],
    handmade_pages: &[HandmadeWebPage],
) -> Result<(), Vec<String>> {
    let mut missing_standard_pages = HashSet::from(STANDARD_PAGES);

    for page in pages {
        missing_standard_pages.remove(page.path.as_str());
    }

    for page in handmade_pages {
        missing_standard_pages.remove(page.path.as_str());
    }

    if missing_standard_pages.is_empty() {
        Ok(())
    } else {
        Err(missing_standard_pages
            .iter()
            .map(std::string::ToString::to_string)
            .collect())
    }
}

fn process_fragments(page: &mut WebPage) -> HashSet<String> {
    let mut fragments_frequency: HashMap<String, u32> = HashMap::new();
    let mut unique_fragments = HashSet::new();

    for element in &mut page.body.elements {
        match element {
            BodyElement::Section { title, id }
            | BodyElement::SubSection { title, id }
            | BodyElement::SubSubSection { title, id } => {
                let fragment = title.to_id();
                let count = fragments_frequency.entry(fragment.clone()).or_insert(0);
                let unique_fragment = format!("{}{count}", &fragment);
                *id = Some(unique_fragment.clone());
                unique_fragments.insert(unique_fragment);
                *fragments_frequency.entry(fragment).or_insert(0) += 1;
            }
            _ => {}
        }
    }

    if page.references.is_some() {
        unique_fragments.insert("references".to_string());
    }

    unique_fragments
}

fn validate_internal_links(
    pages: &mut [WebPage],
    handmade_pages: &[HandmadeWebPage],
) -> Result<(), Vec<(String, Vec<String>)>> {
    let available_paths: HashMap<String, HashSet<String>> = pages
        .iter_mut()
        .map(|page| (page.path.clone(), process_fragments(page)))
        .chain(
            handmade_pages
                .iter()
                .map(|page| (page.path.clone(), HashSet::new())),
        )
        .collect();

    let mut invalid_link_pages: Vec<(String, Vec<String>)> = Vec::new();

    for page in pages {
        let mut invalid_links = HashSet::new();

        let mut formatted_texts = collect_top_level_formatted_texts(page);

        // collect invalid links recursively
        while let Some(text) = formatted_texts.pop_front() {
            for element in &mut text.elements {
                match element {
                    FormattedTextElement::Protected { content }
                    | FormattedTextElement::Italic { content }
                    | FormattedTextElement::Bold { content }
                    | FormattedTextElement::Mono { content }
                    | FormattedTextElement::ExternalLink { content, .. } => {
                        formatted_texts.push_back(content);
                    }
                    FormattedTextElement::InternalLink { path, content } => {
                        formatted_texts.push_back(content);

                        if let Some((page, fragment)) = path.split_once('#') {
                            if let Some(fragments) = available_paths.get(page) {
                                if !fragments.contains(fragment) {
                                    invalid_links.insert(path.clone());
                                }
                            } else {
                                invalid_links.insert(path.clone());
                            }
                        } else if !available_paths.contains_key(path) {
                            invalid_links.insert(path.clone());
                        }
                    }
                    FormattedTextElement::Listing { entries }
                    | FormattedTextElement::Enumeration { entries } => {
                        for entry in entries {
                            formatted_texts.push_back(entry);
                        }
                    }
                    _ => {}
                }
            }
        }

        if !invalid_links.is_empty() {
            invalid_link_pages.push((page.path.clone(), invalid_links.into_iter().collect()));
        }
    }

    if invalid_link_pages.is_empty() {
        Ok(())
    } else {
        Err(invalid_link_pages)
    }
}

fn validate_images(pages: &[WebPage]) -> Result<(), Vec<(String, Vec<String>)>> {
    let mut invalid_images_pages: Vec<(String, Vec<String>)> = Vec::new();

    for page in pages {
        let mut invalid_images = Vec::new();

        if page.header.image.is_some()
            && !page
                .header
                .image
                .as_ref()
                .unwrap()
                .starts_with(IMAGE_BASE_URL)
        {
            invalid_images.push(page.header.image.as_ref().unwrap().to_string());
        }

        for element in &page.body.elements {
            match element {
                BodyElement::Graphic(Graphic::Image(Image { url, .. })) => {
                    if !url.starts_with(IMAGE_BASE_URL) {
                        invalid_images.push(url.to_string());
                    }
                }
                BodyElement::GraphicsMatrix { graphics }
                | BodyElement::GraphicsSlider { graphics } => {
                    for graphic in graphics {
                        if let Graphic::Image(Image { url, .. }) = graphic {
                            if !url.starts_with(IMAGE_BASE_URL) {
                                invalid_images.push(url.to_string());
                            }
                        }
                    }
                }
                BodyElement::Gallery { images } => {
                    for Image { url, .. } in images {
                        if !url.starts_with(IMAGE_BASE_URL) {
                            invalid_images.push(url.to_string());
                        }
                    }
                }
                _ => {}
            }
        }

        if !invalid_images.is_empty() {
            invalid_images_pages.push((page.path.clone(), invalid_images));
        }
    }

    if invalid_images_pages.is_empty() {
        Ok(())
    } else {
        Err(invalid_images_pages)
    }
}

fn validate_videos(pages: &[WebPage]) -> Result<(), Vec<(String, Vec<String>)>> {
    let mut invalid_videos_pages: Vec<(String, Vec<String>)> = Vec::new();

    for page in pages {
        let mut invalid_videos = Vec::new();

        for element in &page.body.elements {
            match element {
                BodyElement::Graphic(Graphic::Video {
                    url, aspect_ratio, ..
                }) => {
                    if !url.starts_with(VIDEO_BASE_URL) || !aspect_ratio.as_str().is_aspect_ratio()
                    {
                        invalid_videos.push(url.to_string());
                    }
                }
                BodyElement::GraphicsMatrix { graphics }
                | BodyElement::GraphicsSlider { graphics } => {
                    for graphic in graphics {
                        if let Graphic::Video {
                            url, aspect_ratio, ..
                        } = graphic
                        {
                            if !url.starts_with(VIDEO_BASE_URL)
                                || !aspect_ratio.as_str().is_aspect_ratio()
                            {
                                invalid_videos.push(url.to_string());
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        if !invalid_videos.is_empty() {
            invalid_videos_pages.push((page.path.clone(), invalid_videos));
        }
    }

    if invalid_videos_pages.is_empty() {
        Ok(())
    } else {
        Err(invalid_videos_pages)
    }
}

pub(crate) fn collect_top_level_formatted_texts(
    page: &mut WebPage,
) -> VecDeque<&mut FormattedText> {
    let mut formatted_texts = VecDeque::new();

    // collect top-level formatted texts
    for element in &mut page.body.elements {
        match element {
            BodyElement::Section { title: text, .. }
            | BodyElement::SubSection { title: text, .. }
            | BodyElement::SubSubSection { title: text, .. }
            | BodyElement::FormattedText(text)
            | BodyElement::Graphic(
                Graphic::Image(Image {
                    caption: Some(text),
                    ..
                })
                | Graphic::Video {
                    caption: Some(text),
                    ..
                }
                | Graphic::Plot {
                    caption: Some(text),
                    ..
                }
                | Graphic::PlotDetails {
                    caption: Some(text),
                    ..
                },
            ) => formatted_texts.push_back(text),
            BodyElement::Table { fields, caption } => {
                for row in fields {
                    for field in row.iter_mut().flatten() {
                        formatted_texts.push_back(field);
                    }
                }
                if let Some(caption) = caption {
                    formatted_texts.push_back(caption);
                }
            }
            BodyElement::GraphicsMatrix { graphics } | BodyElement::GraphicsSlider { graphics } => {
                for graphic in graphics {
                    if let Graphic::Image(Image {
                        caption: Some(text),
                        ..
                    })
                    | Graphic::Video {
                        caption: Some(text),
                        ..
                    }
                    | Graphic::Plot {
                        caption: Some(text),
                        ..
                    }
                    | Graphic::PlotDetails {
                        caption: Some(text),
                        ..
                    } = graphic
                    {
                        formatted_texts.push_back(text);
                    }
                }
            }
            _ => {}
        }
    }

    formatted_texts
}
