//! The word list a plain-words screen may not use: `MODEL_TERMS` of the
//! vendored petri-place.js, read from it, so there is no second copy. Shared
//! by core's placement tests and the app's start screen tests.

const PAGE: &str = include_str!("../fixtures/pflow-xyz/petri-place.js");

pub fn model_terms() -> Vec<&'static str> {
    let list = PAGE
        .split_once("export const MODEL_TERMS = Object.freeze([")
        .and_then(|(_, rest)| rest.split_once("])"))
        .expect("petri-place.js exports MODEL_TERMS")
        .0;
    list.split('\'').skip(1).step_by(2).collect()
}

/// The modelling words in a text, in the order found.
pub fn terms_in(text: &str) -> Vec<String> {
    let terms = model_terms();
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
