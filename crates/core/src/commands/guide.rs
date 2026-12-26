//! `guide.*`: where to start (`placement.rs`). The app's start screen draws
//! this; an agent can ask the same four questions.

use serde_json::{json, Value};

use crate::placement::{table, Answers};
use crate::registry::{always, b, opt, s, ArgType::*, CommandSpec};
use crate::session::{Level, Session};
use crate::{Error, Result};

pub const SET: &[CommandSpec] = &[CommandSpec {
    id: "guide.place",
    label: "Where to Start",
    help: "Four questions in, a starting point out: goal, depth, code and ai take the id of an answer (\"\" to skip \
           one again), `place` takes a pflow.xyz link's fragment (goal:workflow,depth:built), and no arguments reads \
           the current starting point. An answer to depth also sets how much the window shows. Answers last as long \
           as the session; nothing is stored. Returns the placement, the questions with their answers, the two lines \
           the start screen shows and the link fragment.",
    menu: "",
    shortcut: None,
    args: &[
        opt("goal", Str, "what the person wants to do: an answer id from `questions` in the result"),
        opt("depth", Str, "how much of the inside to show: an answer id"),
        opt("code", Str, "how they feel about code: an answer id"),
        opt("ai", Str, "whether they use an AI assistant: an answer id"),
        opt("place", Str, "answers as a link carries them; replaces the current ones"),
        opt("reset", Bool, "forget the current answers first"),
    ],
    enabled: always,
    run: place,
    journal: false,
}];

fn place(sess: &mut Session, a: &Value) -> Result<Value> {
    let t = table();
    let mut given = if b(a, "reset").unwrap_or(false) {
        Answers::new()
    } else {
        sess.placement.clone()
    };
    if let Some(link) = s(a, "place") {
        given = if link.contains("place=") {
            t.parse(link)
        } else {
            t.parse(&format!("place={link}"))
        };
    }
    for q in &t.questions {
        match s(a, &q.id) {
            None => {}
            Some("") => {
                given.remove(&q.id);
            }
            Some(id) if q.answer(id).is_some() => {
                given.insert(q.id.clone(), id.to_string());
            }
            Some(id) => {
                let ids: Vec<&str> = q.answers.iter().map(|a| a.id.as_str()).collect();
                return Err(Error::BadArgs(format!(
                    "{}: no answer {id:?}; the answers are {}",
                    q.id,
                    ids.join(", ")
                )));
            }
        }
    }
    let p = t.place(&given);
    let depth_now = given.get("depth");
    if depth_now != sess.placement.get("depth") {
        sess.view.settings.level = Level::for_depth(&p.level);
    }
    sess.placement = given;
    let (line, because) = p.chip(sess.view.settings.level.name());
    let questions: Vec<Value> = t
        .questions
        .iter()
        .map(|q| {
            let choices: Vec<Value> = q
                .answers
                .iter()
                .map(|a| json!({ "id": a.id, "text": a.text }))
                .collect();
            json!({ "id": q.id, "text": q.text, "default": q.default, "choices": choices })
        })
        .collect();
    let mut out = json!(p);
    out["chip"] = json!([line, because]);
    out["questions"] = json!(questions);
    out["place"] = json!(t.format(&sess.placement));
    out["shown"] = json!(sess.view.settings.level);
    if p.level == "math" {
        out["shown_note"] =
            json!("this app has no separate math depth: the model screens carry the math too");
    }
    Ok(out)
}
