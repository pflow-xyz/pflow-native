//! The answer pages: every example of pflow.xyz's, worked out by this build's
//! engine and told in pflow.xyz's sentences. What is compared here is what
//! pflow.xyz records elsewhere: the line on each example's card
//! (`examples.json`) and the cases that hold its two renderers together
//! (`plain-cases.json`).
#![cfg(feature = "answers")]

use pflow_native_core::answers::{self, examples, in_words, lead, Answer, Page};
use pflow_native_core::commands::file::EXAMPLES;
use pflow_native_core::{registry, Level, Session};
use serde_json::{json, Value};

fn page(id: &str) -> Page {
    answers::page(registry::registry(), id).unwrap_or_else(|e| panic!("{id}: {e}"))
}

/// The number in a text that comes right before `unit`, commas dropped.
fn count_before(text: &str, unit: &str) -> Option<u64> {
    let before = text.split(unit).next().filter(|b| b.len() < text.len())?;
    before
        .split_whitespace()
        .last()?
        .replace(',', "")
        .parse()
        .ok()
}

#[test]
fn every_example_with_a_question_has_a_page_and_opens_here() {
    let ids: Vec<&str> = examples().iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids.len(), 9);
    for e in examples() {
        assert!(EXAMPLES.iter().any(|(n, _)| *n == e.id), "{} opens", e.id);
        assert!(!e.question().is_empty(), "{}: {}", e.id, e.goal);
        let p = page(&e.id);
        assert_eq!(p.question, e.question());
        assert!(!p.answers.is_empty() && !p.engine.is_empty(), "{}", e.id);
        assert!(p.engine.iter().any(|r| !r.artifacts.is_empty()), "{}", e.id);
        assert_eq!(p.about, answers::about());
        for a in &p.answers[1..] {
            assert_eq!(a.lead, "", "{}: one yes or no to a page", e.id);
        }
    }
}

/// The verdict on each example's card, read out of `opensTo`, against the page.
#[test]
fn every_page_agrees_with_the_card() {
    for e in examples() {
        let p = page(&e.id);
        let (card, text, first) = (e.opens_to.as_str(), p.text(), &p.answers[0]);
        let says = |s: &str| assert!(text.contains(s), "{}: {s:?} not in {text:?}", e.id);
        match e.id.as_str() {
            "coffee-shop" => {
                assert!(card.starts_with("it cannot get stuck"));
                assert_eq!(first.lead, "No.");
                let n = count_before(card, " reachable states").unwrap();
                assert_eq!(count_before(&first.why, " situations"), Some(n));
            }
            "tic-tac-toe" => {
                assert!(card.starts_with("best play ends in a draw"));
                assert!(first.say.contains("comes out even"), "{first:?}");
                let n = count_before(card, " positions").unwrap();
                assert_eq!(count_before(&first.why, " positions"), Some(n));
                assert!(!p.yes_or_no && first.lead.is_empty());
            }
            "enzyme-kinetics" | "predator-prey" => {
                assert!(card.contains("ODE"));
                let c = p.curve.as_ref().expect("a curve");
                assert!(!p.yes_or_no && first.lead.is_empty());
                assert!(p.note.as_ref().unwrap().contains("no yes or no"));
                let of = |name: &str| {
                    let s = c.series.iter().find(|s| s.name == name);
                    &s.unwrap_or_else(|| panic!("{name}: {c:?}")).values
                };
                let near =
                    |a: f64, b: f64| assert!((a - b).abs() < 0.5, "{}: {a} is not {b}", e.id);
                let peak = |v: &[f64]| v.iter().copied().fold(f64::MIN, f64::max);
                if e.id == "enzyme-kinetics" {
                    assert!(card.contains("peaks at 9.5") && card.contains("from 50 to 31"));
                    near(peak(of("Complex (C)")), 9.5);
                    let s = of("Substrate (S)");
                    near(s[0], 50.0);
                    near(*s.last().unwrap(), 31.3);
                } else {
                    assert!(card.contains("predators peak at 45") && card.contains("fall from 40"));
                    near(peak(of("Predator")), 45.0);
                    near(of("Prey")[0], 40.0);
                    near(*of("Prey").last().unwrap(), 0.0);
                }
            }
            "producer-consumer" => {
                assert!(card.contains("bounded is proved"));
                assert_eq!(first.lead, "No.");
                let n = count_before(card, " reachable states").unwrap();
                assert_eq!(count_before(&first.why, " situations"), Some(n));
                says("Nothing grows without limit");
                says("can get into 10 different situations");
            }
            "usdc-bridge" => {
                assert!(card.contains("all 5 places always sum to 4,000,000"));
                assert_eq!(first.lead, "Yes.");
                assert_eq!(first.say.matches(" + ").count(), 4, "{first:?}");
                says(" = 4,000,000.");
            }
            "token-supply" => {
                assert!(card.starts_with("the balances always add up to the supply: proved"));
                assert_eq!(first.lead, "Yes.");
                says("alice + bob + carol = total supply");
            }
            "two-philosophers" => {
                assert!(card
                    .starts_with("it can get stuck, in 2 moves: a takes left, then b takes left"));
                assert_eq!(first.lead, "Yes.");
                assert_eq!(first.steps, ["a takes left", "b takes left"]);
                assert!(first.left.ends_with("a waiting, b waiting."), "{first:?}");
            }
            "lost-outro" => {
                assert!(card.contains("never plays") && card.contains("all 7 spots"));
                assert_eq!(first.lead, "No.");
                assert_eq!(count_before(&first.why, " situations"), Some(7));
                says("This never happens: section outro.");
                assert!(
                    !p.answers[1].steps.is_empty(),
                    "the reply does play: {text}"
                );
            }
            other => panic!("{other}: a new example; say here what its card promises"),
        }
        assert!(!text.contains('{') && !text.contains("null"), "{text}");
    }
}

/// pflow.xyz's own cases, through pflow-rs's words and this crate's yes and no,
/// taken apart and put together again.
#[test]
fn the_shared_cases_read_as_on_pflow_xyz() {
    let file: Value =
        serde_json::from_str(include_str!("fixtures/pflow-xyz/plain-cases.json")).unwrap();
    let net = |c: &Value| match &file["nets"][c["net"].as_str().unwrap()] {
        Value::String(path) => {
            let src = match path.rsplit('/').next().unwrap() {
                "teach-two-philosophers.jsonld" => "two-philosophers",
                "teach-lost-outro.jsonld" => "lost-outro",
                "teach-token-supply.jsonld" => "token-supply",
                "producer-consumer.jsonld" => "producer-consumer",
                "usdc-bridge.jsonld" => "usdc-bridge",
                other => panic!("{other}"),
            };
            let (_, src) = EXAMPLES.iter().find(|(n, _)| *n == src).unwrap();
            serde_json::from_str(src).unwrap()
        }
        doc => doc.clone(),
    };
    let (mut held, mut parted) = (0, 0);
    for c in file["cases"].as_array().unwrap() {
        let mut args = json!({});
        if let Some(v) = c.get("vocabulary") {
            args["vocabulary"] = v.clone();
        }
        let (tool, property, status, answer) = if let Some(v) = c.get("verdict") {
            let states = c.get("states").cloned().unwrap_or(json!(0));
            let status = v["status"].as_str().unwrap_or("");
            (
                "verify",
                v["property"].clone(),
                status,
                json!({"state_count": states, "verdicts": [v]}),
            )
        } else if let Some(r) = c.get("search") {
            let endless = r["endless"] == true;
            let answer = json!({"states": r["states"], "complete": r["complete"], "bounded": !endless,
                                "deadlocks": r["stops"], "dead_transitions": r["never"]});
            ("reachability", json!(null), "", answer)
        } else {
            let laws = c["totals"]["laws"].as_array().unwrap().clone();
            let truncated = c["totals"]["truncated"] == true;
            let status = match (laws.is_empty(), truncated) {
                (false, _) => "proved",
                (true, true) => "unknown",
                (true, false) => "none",
            };
            let answer = json!({"p_truncated": truncated, "p_invariants": laws});
            ("invariants", json!({"kind": "totals"}), status, answer)
        };
        let Some(want) = c["text"].as_str() else {
            continue; // the table does not know it: the engine's own line is shown
        };
        let name = &c["name"];
        let said = in_words(tool, &net(c), args, answer).unwrap();
        assert_eq!(said.len(), 1, "{name}");
        let goal = c["goal"].as_str().unwrap_or("");
        let a = Answer::from_text(lead(goal, &property, status), &said[0]);
        assert_eq!(a.text(), want, "{name}");
        held += 1;
        parted += usize::from(!a.steps.is_empty());
    }
    assert!(
        held >= 60 && parted >= 8,
        "{held} held, {parted} with steps"
    );
}

#[test]
fn the_page_leaves_the_open_net_and_its_results_alone() {
    let mut s = Session::default();
    s.execute("file.open_example", json!({"name": "sir"}))
        .unwrap();
    s.execute("sim.ode", json!({"t_end": 2})).unwrap();
    s.journal.clear();
    let (doc, revision, artifacts) = (s.doc.clone(), s.revision, s.artifacts.len());
    let r = s
        .execute("guide.answer", json!({"example": "two-philosophers"}))
        .unwrap();
    assert_eq!(r["answers"][0]["lead"], "Yes.");
    assert_eq!(r["shown"], false);
    assert!(s.answer.is_none() && s.view.settings.level == Level::Model);
    s.execute(
        "guide.answer",
        json!({"example": "two-philosophers", "show": true}),
    )
    .unwrap();
    assert!(s.answer.is_some() && s.view.settings.level == Level::Outcome);
    assert_eq!(
        (&s.doc, s.revision, s.artifacts.len()),
        (&doc, revision, artifacts)
    );
    assert!(s.journal.is_empty(), "never recorded");
    // the start screen and the workbench both put it away
    s.execute("view.start", Value::Null).unwrap();
    assert!(s.answer.is_none() && s.view.settings.level == Level::Outcome);
    let e = s
        .execute("guide.answer", json!({"example": "sir"}))
        .unwrap_err();
    assert!(e.to_string().contains("coffee-shop"), "{e}");
}

/// With no example named it answers the one the start screen suggests.
#[test]
fn the_page_of_the_suggested_example_is_the_default() {
    let mut s = Session::default();
    let r = s.execute("guide.answer", Value::Null).unwrap();
    assert_eq!(r["example"], "coffee-shop");
    s.execute("guide.place", json!({"goal": "music"})).unwrap();
    let r = s.execute("guide.answer", Value::Null).unwrap();
    assert_eq!(r["example"], "lost-outro");
}

#[test]
fn a_sentence_that_does_not_come_apart_is_kept_whole() {
    let odd = "It is what it is. How it happens: 2. backwards.";
    let a = Answer::from_text("No.", odd);
    assert_eq!((a.lead.as_str(), a.say.as_str()), ("No.", odd));
    assert!(a.steps.is_empty());
    // a step whose own name holds the separator
    let text = "It can get stuck. How it happens: 1. wait; 9. then go; 2. stop.";
    let a = Answer::from_text("", text);
    assert_eq!(a.steps, ["wait; 9. then go", "stop"]);
    assert_eq!(a.text(), text);
}
