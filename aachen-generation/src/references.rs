use crate::extensions::StrExtensions;
use crate::ir::{FormattedTextElement, Reference, ReferenceDetails, WebPage};
use crate::validation::collect_top_level_formatted_texts;
use once_cell::sync::Lazy;
use ratelimit::Ratelimiter;
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, USER_AGENT};
use std::collections::{HashMap, HashSet};
use std::fs::OpenOptions;
use std::ops::AddAssign;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

static CACHE_FILE: &str = "references_cache.json";
static CACHE: Lazy<Mutex<HashMap<String, ReferenceDetails>>> =
    Lazy::new(|| Mutex::new(load_cache()));
static CLIENT: Lazy<Mutex<Client>> = Lazy::new(|| Mutex::new(Client::new()));
const ACCEPT_VALUE: HeaderValue = HeaderValue::from_static("application/json");
const AGENT_VALUE: HeaderValue = HeaderValue::from_static("iGEM Wiki Team Aachen 2025 (https://2025.igem.wiki/aachen/; https://gitlab.igem.org/2025/aachen; mailto:igem2025@staff.uni-aachen.de)");
static DOI_LIMITER: Lazy<Mutex<Ratelimiter>> = Lazy::new(|| {
    Mutex::new(
        Ratelimiter::builder(50, Duration::from_secs(1))
            .max_tokens(50)
            .build()
            .unwrap(),
    )
});
static ISBN_LIMITER: Lazy<Mutex<Ratelimiter>> = Lazy::new(|| {
    Mutex::new(
        Ratelimiter::builder(50, Duration::from_secs(1))
            .max_tokens(50)
            .build()
            .unwrap(),
    )
});

pub(crate) fn process_references(pages: &mut [WebPage]) -> Result<(), Vec<(String, Vec<String>)>> {
    let mut invalid_references_pages = Vec::new();

    for page in pages {
        let res = process_references_on_page(page);
        if let Err(invalid_references) = res {
            invalid_references_pages.push((page.path.clone(), invalid_references));
        }
    }

    if invalid_references_pages.is_empty() {
        Ok(())
    } else {
        Err(invalid_references_pages)
    }
}

fn process_references_on_page(page: &mut WebPage) -> Result<(), Vec<String>> {
    let references = collect_references_on_page(page)?;
    if !references.is_empty() {
        replace_references_on_page(page, references);
    }
    Ok(())
}

fn collect_references_on_page(
    page: &mut WebPage,
) -> Result<HashMap<String, (u32, ReferenceDetails)>, Vec<String>> {
    let mut next_id: u32 = 1;
    let mut reference_details = HashMap::new();
    let mut invalid_references = HashSet::new();

    let mut formatted_texts = collect_top_level_formatted_texts(page);

    // collect references recursively
    while let Some(text) = formatted_texts.pop_front() {
        for element in &mut text.elements {
            match element {
                FormattedTextElement::Protected { content }
                | FormattedTextElement::Italic { content }
                | FormattedTextElement::Bold { content }
                | FormattedTextElement::Mono { content }
                | FormattedTextElement::InternalLink { content, .. }
                | FormattedTextElement::ExternalLink { content, .. } => {
                    formatted_texts.push_back(content);
                }
                FormattedTextElement::Listing { entries }
                | FormattedTextElement::Enumeration { entries } => {
                    for entry in entries {
                        formatted_texts.push_back(entry);
                    }
                }
                FormattedTextElement::Reference(reference) => {
                    collect_reference(
                        reference,
                        &mut next_id,
                        &mut reference_details,
                        &mut invalid_references,
                    );
                }
                FormattedTextElement::References { references } => {
                    for reference in references {
                        collect_reference(
                            reference,
                            &mut next_id,
                            &mut reference_details,
                            &mut invalid_references,
                        );
                    }
                }
                _ => {}
            }
        }
    }

    if invalid_references.is_empty() {
        Ok(reference_details)
    } else {
        Err(invalid_references.into_iter().collect())
    }
}

fn collect_reference(
    reference: &mut Reference,
    next_id: &mut u32,
    reference_details: &mut HashMap<String, (u32, ReferenceDetails)>,
    invalid_references: &mut HashSet<String>,
) {
    let details = get_reference_details(reference);
    if let Some(details) = details {
        match details {
            ReferenceDetails::Doi { ref doi, .. } => {
                let id = get_id_by_identifier(doi.as_str(), next_id, reference_details);

                reference_details.insert(doi.clone(), (id, details.clone()));
            }
            ReferenceDetails::Isbn {
                ref isbn13,
                ref isbn10,
                ..
            } => {
                let id = get_id_by_identifier(isbn13.as_str(), next_id, reference_details);

                reference_details.insert(isbn13.clone(), (id, details.clone()));
                if let Some(isbn10) = isbn10 {
                    reference_details.insert(isbn10.clone(), (id, details.clone()));
                }
            }
            ReferenceDetails::Web { ref url, .. } => {
                let id = get_id_by_identifier(url.as_str(), next_id, reference_details);

                reference_details.insert(url.clone(), (id, details));
            }
        }
    } else {
        match reference {
            Reference::Doi { doi, .. } => {
                invalid_references.insert(doi.clone());
            }
            Reference::Isbn { isbn, .. } => {
                invalid_references.insert(isbn.clone());
            }
            Reference::Web { url, .. } => {
                invalid_references.insert(url.clone());
            }
            Reference::Link { .. } => panic!("A reference link shouldn't exist yet."),
        }
    }
}

fn get_id_by_identifier(
    identifier: &str,
    next_id: &mut u32,
    reference_details: &mut HashMap<String, (u32, ReferenceDetails)>,
) -> u32 {
    if let Some((id, _)) = reference_details.get(identifier) {
        *id
    } else {
        let id = *next_id;
        next_id.add_assign(1);
        id
    }
}

fn replace_references_on_page(
    page: &mut WebPage,
    references_map: HashMap<String, (u32, ReferenceDetails)>,
) {
    let mut formatted_texts = collect_top_level_formatted_texts(page);

    // replace references recursively
    while let Some(text) = formatted_texts.pop_front() {
        for element in &mut text.elements {
            match element {
                FormattedTextElement::Protected { content }
                | FormattedTextElement::Italic { content }
                | FormattedTextElement::Bold { content }
                | FormattedTextElement::Mono { content }
                | FormattedTextElement::InternalLink { content, .. }
                | FormattedTextElement::ExternalLink { content, .. } => {
                    formatted_texts.push_back(content);
                }
                FormattedTextElement::Listing { entries }
                | FormattedTextElement::Enumeration { entries } => {
                    for entry in entries {
                        formatted_texts.push_back(entry);
                    }
                }
                FormattedTextElement::Reference(reference) => {
                    *reference = get_link_from_reference(reference, &references_map);
                }
                FormattedTextElement::References { references } => {
                    for reference in references {
                        *reference = get_link_from_reference(reference, &references_map);
                    }
                }
                _ => {}
            }
        }
    }

    let mut values: Vec<(u32, ReferenceDetails)> = references_map
        .into_values()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    values.sort_by_key(|(id, _)| *id);

    let sorted_references: Vec<ReferenceDetails> =
        values.into_iter().map(|(_, details)| details).collect();

    page.references = Some(sorted_references);
}

fn get_link_from_reference(
    reference: &Reference,
    references_map: &HashMap<String, (u32, ReferenceDetails)>,
) -> Reference {
    let id = match reference {
        Reference::Doi { doi } => references_map[&doi.to_lowercase()].0,
        Reference::Isbn { isbn } => references_map[isbn].0,
        Reference::Web { url, .. } => references_map[url].0,
        Reference::Link { .. } => panic!("A reference link shouldn't exist yet."),
    };
    Reference::Link { reference_id: id }
}

fn get_reference_details(reference: &Reference) -> Option<ReferenceDetails> {
    match reference {
        Reference::Doi { doi } => {
            let doi = doi.to_lowercase();
            let mut details = CACHE.lock().unwrap().get(&doi).cloned();
            if details.is_none() {
                details = fetch_doi_details(&doi);
                if let Some(ref details) = details {
                    add_to_cache(details);
                }
            }
            details
        }
        Reference::Isbn { isbn } => {
            let mut details = CACHE.lock().unwrap().get(isbn).cloned();
            if details.is_none() {
                details = fetch_isbn_details(isbn);
                if let Some(ref details) = details {
                    add_to_cache(details);
                }
            }
            details
        }
        Reference::Web { author, title, url } => Some(ReferenceDetails::Web {
            author: author.clone(),
            title: title.clone(),
            url: url.clone(),
        }),
        Reference::Link { .. } => None,
    }
}

fn load_cache() -> HashMap<String, ReferenceDetails> {
    let file = OpenOptions::new().read(true).open(CACHE_FILE).ok();

    match file {
        Some(f) => {
            let references: Vec<ReferenceDetails> = serde_json::from_reader(f).unwrap_or_default();
            let mut references_map = HashMap::new();
            for reference in references {
                match reference {
                    ReferenceDetails::Doi { ref doi, .. } => {
                        references_map.insert(doi.clone(), reference);
                    }
                    ReferenceDetails::Isbn {
                        ref isbn13,
                        ref isbn10,
                        ..
                    } => {
                        references_map.insert(isbn13.clone(), reference.clone());
                        if let Some(isbn10) = isbn10 {
                            references_map.insert(isbn10.clone(), reference.clone());
                        }
                    }
                    ReferenceDetails::Web { ref url, .. } => {
                        references_map.insert(url.clone(), reference);
                    }
                }
            }

            references_map
        }
        None => HashMap::new(),
    }
}

fn add_to_cache(details: &ReferenceDetails) {
    match details {
        ReferenceDetails::Doi { doi, .. } => {
            {
                let mut cache = CACHE.lock().unwrap();
                cache.insert(doi.clone(), details.clone());
            }
            save_cache();
        }
        ReferenceDetails::Isbn { isbn13, isbn10, .. } => {
            {
                let mut cache = CACHE.lock().unwrap();

                cache.insert(isbn13.clone(), details.clone());
                if let Some(isbn10) = isbn10 {
                    cache.insert(isbn10.clone(), details.clone());
                }
            }
            save_cache();
        }
        ReferenceDetails::Web { .. } => {}
    }
}

fn save_cache() {
    let cache = CACHE.lock().unwrap();
    let mut unique_details = cache
        .values()
        .cloned()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    unique_details.sort_by_key(|reference| match reference {
        ReferenceDetails::Doi { doi, .. } => doi.clone(),
        ReferenceDetails::Isbn { isbn13, .. } => isbn13.clone(),
        ReferenceDetails::Web { url, .. } => url.clone(),
    });

    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(CACHE_FILE)
        .unwrap_or_else(|_| panic!("Couldn't open '{CACHE_FILE}'."));
    serde_json::to_writer_pretty(file, &unique_details)
        .unwrap_or_else(|_| panic!("Couldn't serialize and write '{CACHE_FILE}'."));
}

fn fetch_doi_details(doi: &str) -> Option<ReferenceDetails> {
    if let Err(sleep) = DOI_LIMITER.lock().unwrap().try_wait() {
        std::thread::sleep(sleep);
    }

    let res = CLIENT
        .lock()
        .unwrap()
        .get(format!("https://api.crossref.org/works/{doi}"))
        .header(ACCEPT, ACCEPT_VALUE)
        .header(USER_AGENT, AGENT_VALUE)
        .send()
        .ok()?;

    if !res.status().is_success() {
        return None;
    }

    update_limiter(&DOI_LIMITER.lock().unwrap(), res.headers());

    let json = res.json::<serde_json::Value>().ok()?;
    let message = json.get("message")?;
    let doi = message.get("DOI")?.as_str()?.to_string();
    let authors = message
        .get("author")?
        .as_array()?
        .iter()
        .map(|author| {
            if let Some(name) = author.get("name") {
                let name = name.as_str()?.to_string();
                Some(name)
            } else {
                let given = author.get("given")?.as_str()?.chars().next()?;
                let family = author.get("family")?.as_str()?;
                Some(format!("{given}. {family}"))
            }
        })
        .collect::<Option<Vec<_>>>()?;
    let title = message
        .get("title")?
        .as_array()?
        .first()?
        .as_str()?
        .to_string();
    let publisher = message.get("publisher")?.as_str()?.to_string();
    let publish_year = message
        .get("created")?
        .get("date-parts")?
        .as_array()?
        .first()?
        .as_array()?
        .first()?
        .as_u64()?
        .try_into()
        .ok()?;

    Some(ReferenceDetails::Doi {
        doi,
        authors,
        title,
        publisher,
        publish_year,
    })
}

fn fetch_isbn_details(isbn: &str) -> Option<ReferenceDetails> {
    if let Err(sleep) = DOI_LIMITER.lock().unwrap().try_wait() {
        std::thread::sleep(sleep);
    }

    let res = CLIENT
        .lock()
        .unwrap()
        .get(format!(
            "https://openlibrary.org/api/volumes/brief/isbn/{isbn}.json"
        ))
        .header(ACCEPT, ACCEPT_VALUE)
        .header(USER_AGENT, AGENT_VALUE)
        .send()
        .ok()?;

    if !res.status().is_success() {
        return None;
    }

    update_limiter(&ISBN_LIMITER.lock().unwrap(), res.headers());

    let json = res.json::<serde_json::Value>().ok()?;
    let data = json
        .get("records")?
        .as_object()?
        .iter()
        .next()?
        .1
        .get("data")?;
    let (isbn13, isbn10) = {
        let identifiers = data.get("identifiers")?;
        (
            identifiers
                .get("isbn_13")?
                .as_array()?
                .first()?
                .as_str()?
                .replace('-', "")
                .trim()
                .to_string(),
            identifiers
                .get("isbn_10")
                .and_then(|v| v.as_array())
                .and_then(|arr| arr.first())
                .and_then(|v| v.as_str())
                .map(|v| v.replace('-', "").trim().to_string()),
        )
    };
    let url = data.get("url")?.as_str()?.to_string();
    let authors = data
        .get("authors")?
        .as_array()?
        .iter()
        .map(|author| Some(author.get("name")?.as_str()?.to_string()))
        .collect::<Option<Vec<_>>>()?;
    let title = {
        let title = data.get("title")?.as_str()?;
        if let Some(subtitle) = data.get("subtitle") {
            let subtitle = subtitle.as_str()?;
            format!("{title} – {subtitle}")
        } else {
            title.to_string()
        }
    };
    let publisher = data
        .get("publishers")?
        .as_array()?
        .first()?
        .get("name")?
        .as_str()?
        .to_string();
    let publish_year: u32 = data.get("publish_date")?.as_str()?.to_year()?;

    Some(ReferenceDetails::Isbn {
        isbn13,
        isbn10,
        url,
        authors,
        title,
        publisher,
        publish_year,
    })
}

fn update_limiter(limiter: &MutexGuard<Ratelimiter>, headers: &HeaderMap) {
    let new_limit: Option<u64> = headers
        .get("x-rate-limit-limit")
        .and_then(|limit| limit.to_str().ok().and_then(|limit| limit.parse().ok()));
    let new_interval: Option<Duration> = headers
        .get("x-rate-limit-interval")
        .and_then(|limit| limit.to_str().ok().and_then(|limit| limit.to_duration()));

    if let Some(new_limit) = new_limit {
        if let Some(new_interval) = new_interval {
            if new_limit != limiter.refill_amount() || new_interval != limiter.refill_interval() {
                limiter
                    .set_refill_amount(new_limit)
                    .expect("failed to set refill amount");
                limiter
                    .set_refill_interval(new_interval)
                    .expect("failed to set refill interval");
                limiter
                    .set_max_tokens(new_limit)
                    .expect("failed to set max tokens");
            }
        }
    }
}
