use crate::extensions::StrExtensions;
use crate::ir::{BodyElement, FormattedText, Graphic, WebPage};
use regex::Regex;
use std::fs;
use std::ops::AddAssign;

pub(crate) fn process_plots(pages: &mut [WebPage]) -> Result<(), Vec<(String, Vec<String>)>> {
    let mut next_id: u32 = 0;
    let mut invalid_plots_pages: Vec<(String, Vec<String>)> = Vec::new();

    for page in pages {
        let mut invalid_plots = Vec::new();

        for element in &mut page.body.elements {
            match element {
                BodyElement::Graphic(graphic) => {
                    replace_plot(graphic, &mut next_id, &mut invalid_plots);
                }
                BodyElement::GraphicsMatrix { graphics }
                | BodyElement::GraphicsSlider { graphics } => {
                    for graphic in graphics {
                        replace_plot(graphic, &mut next_id, &mut invalid_plots);
                    }
                }
                _ => {}
            }
        }

        if !invalid_plots.is_empty() {
            invalid_plots_pages.push((page.path.clone(), invalid_plots));
        }
    }

    if invalid_plots_pages.is_empty() {
        Ok(())
    } else {
        Err(invalid_plots_pages)
    }
}

fn replace_plot(graphic: &mut Graphic, next_id: &mut u32, invalid_plots: &mut Vec<String>) {
    if let Graphic::Plot {
        file_path,
        aspect_ratio,
        caption,
        alt,
    } = graphic
    {
        if let Some(plot_details) = get_plot_details(next_id, file_path, aspect_ratio, caption, alt)
        {
            *graphic = plot_details;
        } else {
            invalid_plots.push(file_path.clone());
        }
    }
}

fn get_plot_details(
    next_id: &mut u32,
    file_path: &String,
    aspect_ratio: &str,
    caption: &Option<FormattedText>,
    alt: &Option<String>,
) -> Option<Graphic> {
    if !aspect_ratio.is_aspect_ratio() {
        return None;
    }

    let html = fs::read_to_string(format!("./aachen-site/plots/{file_path}")).ok()?;

    let re = Regex::new(
        r#"<div>\s*<script type="text/javascript">(.+?)</script>[\S\s]*<div id="(.+?)"[^>]*>[\S\s]*</div>\s*<script type="text/javascript">(.+?)</script>\s*</div>"#
    ).unwrap();

    if let Some(captures) = re.captures(&html) {
        let mathjax_config = captures.get(1).map_or("", |m| m.as_str()).to_string();
        let old_id = captures.get(2).map_or("", |m| m.as_str());
        let id = format!("{old_id}-generation-id-{next_id}");
        next_id.add_assign(1);
        let script = captures
            .get(3)
            .map_or("", |m| m.as_str().trim())
            .replace(old_id, &id)
            .to_string();

        Some(Graphic::PlotDetails {
            aspect_ratio: aspect_ratio.to_string(),
            mathjax_config,
            id,
            script,
            caption: caption.clone(),
            alt: alt.clone(),
        })
    } else {
        None
    }
}
