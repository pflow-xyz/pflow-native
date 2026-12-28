//! Placement is pflow.xyz's table and pflow.xyz's sum: the cases of pflow-xyz
//! `public/petri-place_test.ts`, over the vendored `placement.json`, and the
//! word list of the vendored `petri-place.js`, so neither has a second copy.

use pflow_native_core::commands::file::EXAMPLES;
use pflow_native_core::placement::{parse_table, table, Answers, Placement};
use pflow_native_core::{Level, Session};
use serde_json::{json, Value};

#[path = "support/model_terms.rs"]
mod model_terms;
use model_terms::terms_in;

const TABLE: &str = include_str!("../vendor/pflow-xyz/placement.json");

fn given(pairs: &[(&str, &str)]) -> Answers {
    pairs
        .iter()
        .map(|(q, a)| (q.to_string(), a.to_string()))
        .collect()
}

fn place(pairs: &[(&str, &str)]) -> Placement {
    table().place(&given(pairs))
}

#[test]
fn the_table_is_usable_and_every_example_it_names_opens_here() {
    let t = parse_table(TABLE).unwrap();
    let ids: Vec<&str> = t.questions.iter().map(|q| q.id.as_str()).collect();
    assert_eq!(ids, ["goal", "depth", "code", "ai"]);
    for (id, p) in &t.personas {
        if let Some(e) = &p.example {
            assert!(EXAMPLES.iter().any(|(n, _)| n == e), "{id}: {e}");
            assert!(p.offer.is_some(), "{id} offers {e} in words");
        }
    }
}

#[test]
fn no_answers_is_the_floor() {
    let p = place(&[]);
    assert_eq!(
        (p.persona.as_str(), p.level.as_str(), p.path.as_str()),
        ("P1", "outcome", "A")
    );
    assert_eq!(
        (p.words.as_str(), p.start.as_slice()),
        ("plain", &["Explore".to_string()][..])
    );
    assert!(p.given.is_empty() && p.reasons.is_empty());
    assert_eq!(
        p.answers,
        given(&[
            ("goal", "unsure"),
            ("depth", "answer"),
            ("code", "none"),
            ("ai", "none")
        ])
    );
    assert_eq!(
        p.chip("outcome").1,
        "Because: nothing is answered yet, so this is where everyone starts."
    );
}

#[test]
fn the_designs_own_example() {
    let p = place(&[
        ("goal", "understand"),
        ("depth", "answer"),
        ("ai", "claude"),
    ]);
    let (line, because) = p.chip(&p.level);
    assert_eq!(line, "Start here: Explore, then Converse   ·   Path: First verdict   ·   Words: plain   ·   Depth: outcome");
    assert_eq!(because, "Because: you want to understand a system; you want the answer, not the inside; you have Claude.");
    assert!(
        p.chip("math").0.ends_with("Depth: math"),
        "the depth shown now, not the one chosen first"
    );
}

#[test]
fn each_goal_reaches_its_own_start_and_outweighs_a_nudge() {
    for (goal, want) in [
        ("understand", "P1"),
        ("contract", "P2"),
        ("workflow", "P3"),
        ("prove", "P4"),
        ("teach", "P5"),
        ("music", "P6"),
        ("unsure", "P1"),
    ] {
        assert_eq!(place(&[("goal", goal)]).persona, want, "{goal}");
        let nudged = place(&[("goal", goal), ("depth", "math"), ("code", "solidity")]);
        assert_eq!(nudged.persona, want, "{goal} with nudges");
    }
    // one nudge decides; two that disagree tie, which goes to the floor
    assert_eq!(place(&[("code", "solidity")]).persona, "P2");
    assert_eq!(place(&[("depth", "math")]).persona, "P4");
    assert_eq!(
        place(&[("depth", "math"), ("code", "solidity")]).persona,
        "P1"
    );
}

#[test]
fn depth_is_the_level_and_the_toolchain_follows_the_code_answer() {
    for (a, level) in [("answer", "outcome"), ("built", "model"), ("math", "math")] {
        assert_eq!(place(&[("depth", a)]).level, level);
    }
    assert_eq!(
        place(&[("code", "rust")]).toolchain.as_deref(),
        Some("rust")
    );
    assert_eq!(place(&[("code", "read")]).toolchain, None);
    assert_eq!(
        place(&[("goal", "workflow")]).status.as_deref(),
        Some("mining")
    );
    let music = place(&[("goal", "music")]);
    assert_eq!(
        (music.example.as_deref(), music.path.as_str(), music.note),
        (Some("lost-outro"), "F", None)
    );
    assert_eq!(music.path_title, "Your track, taken apart");
}

#[test]
fn the_contract_goal_opens_on_the_token_supply_at_the_model_level_unless_told() {
    let p = place(&[("goal", "contract")]);
    assert_eq!(
        (p.persona.as_str(), p.example.as_deref(), p.level.as_str()),
        ("P2", Some("token-supply"), "model")
    );
    assert_eq!(p.opens(), Level::Outcome, "here, on the answer");
    for (depth, level) in [("answer", "outcome"), ("built", "model"), ("math", "math")] {
        let p = place(&[("goal", "contract"), ("depth", depth)]);
        assert_eq!(p.level, level);
        assert_eq!(p.opens(), Level::for_depth(level));
    }
}

#[test]
fn the_fragment_round_trips_and_drops_what_it_does_not_know() {
    let t = table();
    let a = given(&[
        ("goal", "contract"),
        ("depth", "built"),
        ("code", "go"),
        ("ai", "claude"),
    ]);
    let text = "goal:contract,depth:built,code:go,ai:claude";
    assert_eq!(t.format(&a), text);
    assert_eq!(t.parse(&format!("#place={text}")), a);
    assert_eq!(
        t.parse(&format!(
            "#place={}",
            text.replace(':', "%3A").replace(',', "%2C")
        )),
        a
    );
    assert_eq!(
        t.parse("#view=abc&place=depth:math"),
        given(&[("depth", "math")])
    );
    assert_eq!(
        t.parse("#place=goal:rm-rf,depth:built,x:y,<script>:1,goal"),
        given(&[("depth", "built")])
    );
    assert_eq!(t.parse(""), Answers::new());
    assert_eq!(t.parse("#place=%E0%A4%A"), Answers::new());
}

#[test]
fn a_broken_table_is_refused() {
    assert!(parse_table("{\"version\": 2}").is_err());
    assert!(parse_table(&TABLE.replacen("\"version\": 1", "\"version\": 2", 1)).is_err());
    let mut bad: Value = serde_json::from_str(TABLE).unwrap();
    bad["questions"][0]["answers"][0]["weights"] = json!({"P9": 1});
    assert!(parse_table(&bad.to_string()).unwrap_err().contains("P9"));
    let mut bad: Value = serde_json::from_str(TABLE).unwrap();
    bad["personas"]["P2"]["level"] = json!("deep");
    let e = parse_table(&bad.to_string()).unwrap_err();
    assert!(e.contains("P2 opens at deep"), "{e}");
}

#[test]
fn nothing_the_table_says_uses_a_modelling_term() {
    assert_eq!(model_terms::model_terms().len(), 37);
    assert_eq!(
        terms_in("Each place holds tokens; a transition fires."),
        ["place", "tokens", "transition", "fires"]
    );
    assert!(terms_in("A marketplace of replaceable parts, with a network.").is_empty());
    let t = table();
    let mut texts: Vec<String> = vec![];
    for q in &t.questions {
        texts.push(q.text.clone());
        texts.extend(
            q.answers
                .iter()
                .flat_map(|a| [a.text.clone(), a.because.clone()]),
        );
    }
    for p in t.personas.values() {
        texts.extend(p.note.iter().chain(&p.offer).cloned());
    }
    texts.extend(t.paths.values().chain(t.levels.values()).cloned());
    for pairs in [
        &[][..],
        &[("goal", "contract"), ("ai", "claude")],
        &[("goal", "music"), ("depth", "answer")],
    ] {
        let (line, because) = place(pairs).chip("outcome");
        texts.extend([line, because]);
    }
    for text in texts {
        assert_eq!(terms_in(&text), Vec::<String>::new(), "{text}");
    }
}

#[test]
fn guide_place_keeps_the_answers_in_the_session_and_depth_sets_the_level() {
    let mut s = Session::default();
    assert_eq!(
        s.view.settings.level,
        Level::Model,
        "headless callers see what they saw"
    );
    let r = s
        .execute("guide.place", json!({"goal": "workflow"}))
        .unwrap();
    assert_eq!(
        (r["persona"].as_str(), r["place"].as_str()),
        (Some("P3"), Some("goal:workflow"))
    );
    assert_eq!(s.view.settings.level, Level::Model, "no depth was answered");
    let r = s
        .execute("guide.place", json!({"depth": "answer"}))
        .unwrap();
    assert_eq!(r["place"], "goal:workflow,depth:answer");
    assert_eq!(r["shown"], "outcome");
    let r = s.execute("guide.place", json!({"depth": "math"})).unwrap();
    assert_eq!(
        (r["level"].as_str(), r["shown"].as_str()),
        (Some("math"), Some("model"))
    );
    assert!(r["shown_note"].is_string());
    let r = s.execute("guide.place", json!({"goal": ""})).unwrap();
    assert_eq!(r["place"], "depth:math");
    let e = s
        .execute("guide.place", json!({"goal": "fly"}))
        .unwrap_err()
        .to_string();
    assert!(e.contains("understand"), "{e}");
    let r = s
        .execute(
            "guide.place",
            json!({"reset": true, "place": "#place=code:rust"}),
        )
        .unwrap();
    assert_eq!(r["toolchain"], "rust");
    assert!(s.journal.is_empty(), "never recorded");
    let st = s.execute("session.dump_state", Value::Null).unwrap();
    assert!(!st.to_string().contains("code:rust") && st.get("placement").is_none());
}
