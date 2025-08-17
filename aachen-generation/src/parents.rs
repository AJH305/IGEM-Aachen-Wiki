use crate::generate_pages_helpers::HandmadeWebPage;
use crate::ir::WebPage;
use std::collections::HashMap;

pub(crate) fn process_parents(
    pages: &mut [WebPage],
    handmade_pages: &[HandmadeWebPage],
) -> Result<(), Vec<(String, String)>> {
    let available_paths: HashMap<String, String> = pages
        .iter()
        .map(|page| (page.path.clone(), page.header.title.to_string()))
        .chain(
            handmade_pages
                .iter()
                .map(|page| (page.path.clone(), page.name.clone())),
        )
        .collect();

    let direct_parents: HashMap<String, String> = pages
        .iter()
        .filter_map(|page| {
            if let Some((_parent_name, parent_path)) = page.header.parents.first() {
                Some((page.path.clone(), parent_path.clone()))
            } else {
                None
            }
        })
        .collect();

    let mut invalid_parents: Vec<(String, String)> = Vec::new();

    for page in pages {
        if let Some((_parent_name, parent_path)) = page.header.parents.first() {
            if let Some(parent_title) = available_paths.get(parent_path) {
                let mut parents = vec![(parent_title.clone(), parent_path.clone())];
                while parents.last().unwrap().1 != "/" {
                    if let Some(next_parent) = direct_parents.get(&parents.last().unwrap().1) {
                        if *next_parent == page.path {
                            parents = vec![("Parent Loop Detected".into(), "/".into())];
                            invalid_parents.push((page.path.clone(), parent_path.clone()));
                            break;
                        }

                        if let Some(next_parent_title) = available_paths.get(next_parent) {
                            parents.push((next_parent_title.clone(), next_parent.clone()));
                        } else {
                            parents.push(("Unknown".into(), next_parent.clone()));
                        }
                    } else {
                        parents.push(("Home".into(), "/".into()));
                    }
                }

                parents.reverse();
                page.header.parents = parents;
            } else {
                invalid_parents.push((page.path.clone(), parent_path.clone()));
            }
        } else {
            page.header.parents.push(("Home".into(), "/".into()));
        }
    }

    if invalid_parents.is_empty() {
        Ok(())
    } else {
        Err(invalid_parents)
    }
}
