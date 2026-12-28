//! The answer page of an example: the question pflow.xyz asks of it, answered
//! here and now by this build's own engine, in plain words.
//!
//! Nothing on the page is written here. The question is pflow.xyz's
//! (`examples.json`, `goals.json`). The answer is worked out in a session of
//! its own, by the registry commands the example's saved view names, so the
//! open net and its results are left alone. The sentences are the one table
//! pflow.xyz has (`plain-answers.json`), filled by pflow-rs (`pflow-hosted`,
//! the crate behind the local MCP server); this module hands it the engine's
//! result and takes the text it gives back apart again, so a screen can set
//! the steps as a list. `tests/answers.rs` holds the two copies of the table
//! to each other over pflow.xyz's own cases.
//!
//! What pflow-rs has no sentence for is not given one: a curve is drawn, and
//! the page says that its question has no yes or no.
//!
//! Feature `answers` (the native app and the CLI). pflow.xyz's browser module
//! is built without it: the page has its own renderer.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::artifact::{Artifact, ArtifactData, Series};
use crate::registry::Registry;
use crate::session::{Session, Step};
use crate::{Document, Error, Result};

/// One of pflow.xyz's examples and the question saved with it.
#[derive(Debug, Clone, Deserialize)]
pub struct Example {
    pub id: String,
    pub title: String,
    pub goal: String,
    /// What pflow.xyz's card says it opens to; only a test reads it.
    #[serde(rename = "opensTo")]
    pub opens_to: String,
    spec: Spec,
}

#[derive(Debug, Clone, Deserialize)]
struct Spec {
    calls: Vec<Call>,
}

#[derive(Debug, Clone, Deserialize)]
struct Call {
    command: String,
    #[serde(default)]
    args: Value,
}

impl Example {
    /// Its question in plain words.
    pub fn question(&self) -> &'static str {
        question(&self.goal)
    }
}

/// pflow.xyz's examples, in the order it shows them.
pub fn examples() -> &'static [Example] {
    #[derive(Deserialize)]
    struct File {
        examples: Vec<Example>,
    }
    static ALL: OnceLock<Vec<Example>> = OnceLock::new();
    ALL.get_or_init(|| {
        let f: File = serde_json::from_str(include_str!("../vendor/pflow-xyz/examples.json"))
            .expect("the vendored examples.json is checked by tests/answers.rs");
        f.examples
    })
}

/// A goal's question (`goals.json`), or "" for a goal it does not have.
fn question(goal: &str) -> &'static str {
    static ALL: OnceLock<Value> = OnceLock::new();
    let v = ALL.get_or_init(|| {
        serde_json::from_str(include_str!("../vendor/pflow-xyz/goals.json"))
            .expect("the vendored goals.json is checked by tests/answers.rs")
    });
    let found = v["goals"].as_array().into_iter().flatten();
    found
        .filter(|g| g["id"] == goal)
        .find_map(|g| g["question"].as_str())
        .unwrap_or("")
}

type Texts = BTreeMap<String, String>;

/// The parts of the table read here: which answer is a yes and which a no,
/// the openings of the parts of a sentence, and the lines about a curve and a
/// best move, for which pflow-rs has no words.
#[derive(Deserialize)]
struct Table {
    lead: Texts,
    questions: BTreeMap<String, BTreeMap<String, Texts>>,
    why: Texts,
    how: Texts,
    run: Texts,
    #[serde(rename = "move")]
    play: Texts,
    model_note: String,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../vendor/pflow-xyz/plain-answers.json"))
            .expect("the vendored plain-answers.json is checked by tests/answers.rs")
    })
}

fn text<'a>(from: &'a Texts, key: &str) -> &'a str {
    from.get(key).map_or("", String::as_str)
}

/// "Yes.", "No.", "Can't tell." or nothing, for an engine's answer about a
/// property to a goal's question.
pub fn lead(goal: &str, property: &Value, status: &str) -> &'static str {
    let kind = match property["kind"].as_str().unwrap_or("") {
        // staying under a limit does not answer whether it grows without end
        "bounded" if property["bound"].as_f64().unwrap_or(0.0) > 0.0 => "bounded.limit",
        kind => kind,
    };
    let t = table();
    let Some(q) = t.questions.get(goal) else {
        return "";
    };
    if status == "unknown" {
        return text(&t.lead, "unknown");
    }
    q.get(kind)
        .and_then(|k| k.get(status))
        .map_or("", |key| text(&t.lead, key))
}

/// One answer, in the parts a screen sets apart. Joined in this order they
/// are the sentence pflow-rs gave.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Answer {
    /// Yes, No or Can't tell; empty when the question has none, and for every
    /// answer after the first.
    pub lead: String,
    pub say: String,
    /// What was checked, or what the answer follows from.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub why: String,
    /// How it happens: the line before the steps, the steps, and what is left.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub how: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub left: String,
}

impl Answer {
    /// The whole answer as one text.
    pub fn text(&self) -> String {
        let steps: Vec<String> = self
            .steps
            .iter()
            .enumerate()
            .map(|(i, s)| format!("{}. {s}", i + 1))
            .collect();
        let steps = if steps.is_empty() {
            String::new()
        } else {
            format!("{}.", steps.join("; "))
        };
        [
            &self.lead, &self.say, &self.why, &self.how, &steps, &self.left,
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" ")
    }

    /// Takes a sentence of pflow-rs's apart where the table's own words begin
    /// a new part. If the parts do not add up to the sentence again, it is
    /// kept whole.
    pub fn from_text(lead: &str, whole: &str) -> Self {
        let t = table();
        let mut a = Answer {
            lead: lead.into(),
            ..Answer::default()
        };
        let mut rest = whole;
        let opening = |s: &str| format!(" {}", s.split('{').next().unwrap_or(s));
        // the last part first: what is left, the steps, then the reason
        if let Some(i) = rest.rfind(&opening(text(&t.how, "left"))) {
            (rest, a.left) = (&rest[..i], rest[i + 1..].into());
        }
        let found = ["steps", "loop", "grow", "start", "unsaid"]
            .iter()
            .filter_map(|k| Some((rest.find(&format!(" {}", text(&t.how, k)))?, k)))
            .min();
        if let Some((i, k)) = found {
            let intro = text(&t.how, k);
            let tail = rest[i + 1 + intro.len()..].trim_start();
            a.how = intro.into();
            let mut tail = tail.strip_suffix('.').unwrap_or(tail);
            let mut n = 1;
            while let Some(step) = tail.strip_prefix(&format!("{n}. ")) {
                n += 1;
                match step.split_once(&format!("; {n}. ")) {
                    Some((this, _)) => {
                        a.steps.push(this.into());
                        tail = &step[this.len() + 2..];
                    }
                    None => {
                        a.steps.push(step.into());
                        break;
                    }
                }
            }
            rest = &rest[..i];
        }
        let why = t.why.values().map(|w| opening(w));
        if let Some(i) = why.filter_map(|w| rest.find(&w)).min() {
            (rest, a.why) = (&rest[..i], rest[i + 1..].into());
        }
        a.say = rest.into();
        let whole = [lead, whole].join(" ");
        if a.text() == whole.trim_start() {
            a
        } else {
            Answer {
                lead: lead.into(),
                say: whole[lead.len() + 1..].into(),
                ..Answer::default()
            }
        }
    }
}

/// A result of one of the checks the words are about, as pflow-rs says it:
/// `tool` is the hosted tool whose answer it has the shape of.
pub fn in_words(tool: &str, net: &Value, args: Value, answer: Value) -> Result<Vec<String>> {
    let mut args = args;
    args["net"] = net.clone();
    let said = pflow_hosted::answer(
        "words_around",
        &json!({ "tool": tool, "args": args, "answer": answer }),
    )
    .map_err(Error::Invalid)?;
    let words = &said["in_plain_words"];
    if words["about"].as_str().is_some_and(|a| a != about()) {
        return Err(Error::Invalid(
            "pflow-rs and pflow-xyz.lock hold two versions of the plain answers".into(),
        ));
    }
    let list = words["answers"].as_array().into_iter().flatten();
    Ok(list
        .filter_map(|a| a.as_str().map(String::from))
        .filter(|a| !a.is_empty())
        .collect())
}

/// The line every answer carries: it is about the model.
pub fn about() -> &'static str {
    &table().model_note
}

/// A curve, with the names its amounts have in the model.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Curve {
    pub title: String,
    pub axis: String,
    pub x: Vec<f64>,
    pub series: Vec<Series>,
}

/// One command that was run for the page, and what the engine gave.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ran {
    #[serde(flatten)]
    pub step: Step,
    pub artifacts: Vec<Artifact>,
}

/// An example's answer page.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Page {
    pub example: String,
    pub title: String,
    pub goal: String,
    pub question: String,
    /// Whether the question is one a yes or a no answers.
    pub yes_or_no: bool,
    pub answers: Vec<Answer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve: Option<Curve>,
    /// What a page without a yes or a no, or without a sentence, says of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub about: String,
    /// What the engine said, as its commands gave it.
    pub engine: Vec<Ran>,
}

impl Page {
    /// Everything it says before "What the engine said", as one text.
    pub fn text(&self) -> String {
        let answers = self.answers.iter().map(Answer::text);
        answers
            .chain(self.note.clone())
            .chain([self.about.clone()])
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Works out the answer page of an example, now.
pub fn page(registry: &'static Registry, id: &str) -> Result<Page> {
    let ex = examples().iter().find(|e| e.id == id).ok_or_else(|| {
        let ids: Vec<&str> = examples().iter().map(|e| e.id.as_str()).collect();
        Error::NotFound(format!(
            "no question is saved with an example {id:?}; the ones with an answer page are {}",
            ids.join(", ")
        ))
    })?;
    let (_, src) = crate::commands::file::EXAMPLES
        .iter()
        .find(|(n, _)| *n == id)
        .ok_or_else(|| Error::NotFound(format!("no example {id:?}")))?;
    let mut s = Session::with_registry(Document::from_json(src.as_bytes())?, registry);
    let net = s.doc.to_value();
    let t = table();
    let mut p = Page {
        example: ex.id.clone(),
        title: ex.title.clone(),
        goal: ex.goal.clone(),
        question: ex.question().into(),
        yes_or_no: t.questions.contains_key(&ex.goal),
        answers: vec![],
        curve: None,
        note: None,
        about: about().into(),
        engine: vec![],
    };
    // pflow.xyz's page asks its own `sim.recommend` which engine suits a net
    // before a run; the run saved after it is that choice, already made
    let calls = ex.spec.calls.iter();
    for c in calls.filter(|c| c.command != "sim.recommend") {
        let had = s.artifacts.len();
        let r = s.execute_unjournaled(&c.command, c.args.clone())?;
        let artifacts = s.artifacts[had..].to_vec();
        let mut said = say(&ex.goal, &net, &s.doc, c, &r)?;
        // one yes or no to a page: the answers after it only add to it
        if !p.answers.is_empty() {
            said.iter_mut().for_each(|a| a.lead.clear());
        }
        p.answers.append(&mut said);
        if p.curve.is_none() {
            p.curve = artifacts.iter().find_map(|a| curve(&s.doc, a));
        }
        p.engine.push(Ran {
            step: Step {
                command: c.command.clone(),
                args: c.args.clone(),
            },
            artifacts,
        });
    }
    p.note = if p.curve.is_some() && p.answers.iter().all(|a| a.lead.is_empty()) {
        Some("There is no yes or no to this question: the answer is the picture.".into())
    } else if p.answers.is_empty() {
        Some("There is no sentence for this answer here, only what the engine said.".into())
    } else {
        None
    };
    Ok(p)
}

/// What one command's result says in plain words; nothing when the table has
/// no sentence for it.
fn say(goal: &str, net: &Value, doc: &Document, c: &Call, r: &Value) -> Result<Vec<Answer>> {
    let one = |property: &Value, status: &str, said: Vec<String>| {
        said.iter()
            .map(|s| Answer::from_text(lead(goal, property, status), s))
            .collect::<Vec<_>>()
    };
    let verdict = |v: Value, states: &Value| {
        let answer = json!({ "state_count": states, "verdicts": [v] });
        in_words("verify", net, json!({}), answer)
    };
    Ok(match c.command.as_str() {
        "analysis.verify" => {
            let mut out = vec![];
            for v in r["verdicts"].as_array().into_iter().flatten() {
                let status = v["status"].as_str().unwrap_or("");
                let said = verdict(v.clone(), &r["state_count"])?;
                out.extend(one(&v["property"], status, said));
            }
            out
        }
        "analysis.reach" => {
            let (status, method) = match (r["answer"].as_str(), r["method"].as_str()) {
                (Some("yes"), _) => ("proved", "exhaustive"),
                (Some("no"), Some("invariant")) => ("refuted", "structural"),
                (Some("no"), _) => ("refuted", "exhaustive"),
                _ => ("unknown", "partial"),
            };
            let mut v = json!({
                "property": { "kind": "reachable", "target": c.args["to"] },
                "status": status, "method": method, "detail": "",
            });
            if status == "proved" {
                let steps = r["witness"]["trace"]["steps"].as_array();
                let steps: Vec<&str> = steps
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect();
                v["evidence"] = json!(if steps.is_empty() {
                    "firing sequence: (already satisfied at the initial marking)".to_string()
                } else {
                    format!("firing sequence: {}", steps.join(" → "))
                });
            }
            let states = match status {
                "refuted" => &r["witness"]["exhaustive"]["states"],
                _ => &r["search"]["states"],
            };
            one(&v["property"], status, verdict(v.clone(), states)?)
        }
        "analysis.reachability" => {
            let stops = r["deadlocks"].as_array().map_or(0, Vec::len);
            let answer = json!({
                "states": r["states"],
                "complete": r["complete"] == true && r["bounded"] == true,
                "bounded": r["bounded"],
                "deadlocks": stops,
                "dead_transitions": r["never_fired"],
            });
            one(
                &Value::Null,
                "",
                in_words("reachability", net, json!({}), answer)?,
            )
        }
        "analysis.invariants" if r["p_truncated"].is_boolean() => {
            let status = match (&r["p_invariants"], &r["p_truncated"]) {
                (Value::Array(l), _) if !l.is_empty() => "proved",
                (_, Value::Bool(true)) => "unknown",
                _ => "none",
            };
            let answer =
                json!({ "p_truncated": r["p_truncated"], "p_invariants": r["p_invariants"] });
            one(
                &json!({"kind": "totals"}),
                status,
                in_words("invariants", net, json!({}), answer)?,
            )
        }
        "sim.ode" => vec![Answer {
            why: text(&table().run, "smooth").into(),
            ..Answer::default()
        }],
        // The one case the examples have: played out to the end, and even.
        "game.move" if r["exact"] == true && r["value"].as_f64() == Some(0.0) => {
            let m = &table().play;
            let step = r["transition"].as_str().map(|t| name(doc, t));
            let best = step.map(|s| text(m, "best").replace("{step}", &s));
            let nodes = grouped(r["nodes"].as_u64().unwrap_or(0));
            vec![Answer {
                say: [text(m, "even").to_string()]
                    .into_iter()
                    .chain(best)
                    .collect::<Vec<_>>()
                    .join(" "),
                why: text(m, "searched").replace("{nodes}", &nodes),
                ..Answer::default()
            }]
        }
        _ => vec![],
    })
}

/// A run over time as the picture of the answer.
fn curve(doc: &Document, a: &Artifact) -> Option<Curve> {
    let ArtifactData::TimeSeries { x, series, .. } = &a.data else {
        return None;
    };
    // in a net of several colors a series is `place.color`; the color is only
    // told when the place has more than one of them
    let place = |s: &Series| match s.name.rsplit_once('.') {
        Some((p, color)) if doc.place(p).is_some() => (p.to_string(), Some(color.to_string())),
        _ => (s.name.clone(), None),
    };
    let named = |s: &Series| {
        let (id, color) = place(s);
        let one = series.iter().filter(|o| place(o).0 == id).count() == 1;
        Series {
            name: match color {
                Some(c) if !one => format!("{} ({c})", name(doc, &id)),
                _ => name(doc, &id),
            },
            ..s.clone()
        }
    };
    Some(Curve {
        title: text(&table().run, "title").into(),
        axis: text(&table().run, "axis").into(),
        x: x.clone(),
        series: series.iter().map(named).collect(),
    })
}

/// An element's own label, else its id with the underscores read as spaces.
fn name(doc: &Document, id: &str) -> String {
    let label = doc
        .place(id)
        .and_then(|p| p.label.clone())
        .or_else(|| doc.transition(id).and_then(|t| t.label.clone()));
    label
        .filter(|l| !l.trim().is_empty())
        .unwrap_or_else(|| id.replace('_', " "))
}

/// 2299 as "2,299".
fn grouped(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
