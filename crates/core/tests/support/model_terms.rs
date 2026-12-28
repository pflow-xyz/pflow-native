//! The word list a plain-words screen may not use: `MODEL_TERMS` of the
//! vendored petri-place.js, read from it, so there is no second copy. Shared
//! by core's placement tests and the app's start screen tests.

const PAGE: &str = include_str!("../fixtures/pflow-xyz/petri-place.js");

pub fn model_terms() -> Vec<&'static str> {
    list("MODEL_TERMS")
}

fn list(name: &str) -> Vec<&'static str> {
    let list = PAGE
        .split_once(&format!("export const {name} = Object.freeze(["))
        .and_then(|(_, rest)| rest.split_once("])"))
        .expect("petri-place.js exports the list")
        .0;
    list.split('\'').skip(1).step_by(2).collect()
}

/// The modelling words in a text, in the order found.
pub fn terms_in(text: &str) -> Vec<String> {
    words_in(text, &model_terms())
}

fn words_in(text: &str, terms: &[&str]) -> Vec<String> {
    let mut found: Vec<String> = vec![];
    for w in text
        .to_lowercase()
        .split(|c: char| !c.is_ascii_lowercase())
        .filter(|w| !w.is_empty())
    {
        if terms.contains(&w) && !found.iter().any(|f| f == w) {
            found.push(w.to_string());
        }
    }
    found
}

/// `VERDICT_TERMS`: the words an engine gives a verdict in. The answer page
/// may not use them either, outside what the engine said.
#[allow(dead_code)]
pub fn verdict_terms() -> Vec<&'static str> {
    list("VERDICT_TERMS")
}

/// The modelling words and the verdict words in a text.
#[allow(dead_code)]
pub fn outcome_terms_in(text: &str) -> Vec<String> {
    let mut found = terms_in(text);
    found.extend(words_in(text, &verdict_terms()));
    found
}
