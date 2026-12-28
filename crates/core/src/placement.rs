//! Placement: four questions in, a starting point out. The table is
//! pflow.xyz's own (`vendor/pflow-xyz/placement.json`, held by
//! `pflow-xyz.lock`), and a starting point is a sum over its weights, the same
//! one as pflow-xyz `public/petri-place.js`; `tests/placement.rs` runs that
//! file's cases. Nothing here is stored: a person's answers last as long as
//! the session, and [`format`] writes them as the fragment a pflow.xyz link
//! carries (`#place=goal:workflow,depth:built`).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::session::Level;

/// Question id → answer id, for the questions answered.
pub type Answers = BTreeMap<String, String>;

#[derive(Debug, Clone, Deserialize)]
pub struct Answer {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub because: String,
    pub level: Option<String>,
    pub toolchain: Option<String>,
    #[serde(default)]
    pub assistant: bool,
    #[serde(default)]
    pub weights: BTreeMap<String, i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Question {
    pub id: String,
    pub text: String,
    pub default: String,
    pub answers: Vec<Answer>,
}

impl Question {
    pub fn answer(&self, id: &str) -> Option<&Answer> {
        self.answers.iter().find(|a| a.id == id)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Persona {
    pub name: String,
    pub entry: String,
    pub path: String,
    pub words: String,
    /// The depth it opens at when the person has not said one.
    pub level: Option<String>,
    pub example: Option<String>,
    pub status: Option<String>,
    pub note: Option<String>,
    pub offer: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Table {
    pub version: i64,
    pub questions: Vec<Question>,
    pub tie: String,
    pub personas: BTreeMap<String, Persona>,
    pub paths: BTreeMap<String, String>,
    pub levels: BTreeMap<String, String>,
}

/// The starting point for some answers. Every field is read from the table.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Placement {
    pub answers: Answers,
    /// The questions that were answered, in the table's order.
    pub given: Vec<String>,
    pub persona: String,
    pub name: String,
    /// The depth asked for, or else the one the starting point opens at:
    /// outcome, model or math.
    pub level: String,
    pub start: Vec<String>,
    pub path: String,
    pub path_title: String,
    pub words: String,
    pub toolchain: Option<String>,
    pub example: Option<String>,
    pub offer: Option<String>,
    pub status: Option<String>,
    pub note: Option<String>,
    pub reasons: Vec<String>,
}

/// The vendored table, read once.
pub fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        parse_table(include_str!("../vendor/pflow-xyz/placement.json"))
            .expect("the vendored placement table is checked by tests/placement.rs")
    })
}

fn is_id(s: &str) -> bool {
    let b = s.as_bytes();
    (1..=24).contains(&b.len())
        && b[0].is_ascii_lowercase()
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

/// A table that can be used, or what is wrong with it.
pub fn parse_table(src: &str) -> Result<Table, String> {
    let t: Table = serde_json::from_str(src).map_err(|e| format!("placement: {e}"))?;
    if t.version != 1 {
        return Err("placement: not a version 1 table".into());
    }
    for q in &t.questions {
        if !is_id(&q.id) || q.answer(&q.default).is_none() {
            return Err(format!(
                "placement: question {} needs answers and a default among them",
                q.id
            ));
        }
        for a in &q.answers {
            if !is_id(&a.id) {
                return Err(format!("placement: {} has an answer with a bad id", q.id));
            }
            if let Some(p) = a.weights.keys().find(|p| !t.personas.contains_key(*p)) {
                return Err(format!(
                    "placement: {}:{} weighs {p}, which is not in the table",
                    q.id, a.id
                ));
            }
        }
    }
    if !t.personas.contains_key(&t.tie) {
        return Err("placement: the tie goes to a starting point that is not in the table".into());
    }
    for (id, p) in &t.personas {
        if !t.paths.contains_key(&p.path) || !t.levels.contains_key(&p.entry) {
            return Err(format!(
                "placement: {id} names a path or a level that is not in the table"
            ));
        }
    }
    let depths = |l: &str| {
        let q = t.question("depth");
        q.is_some_and(|q| q.answers.iter().any(|a| a.level.as_deref() == Some(l)))
    };
    for (id, p) in &t.personas {
        if let Some(l) = p.level.as_deref().filter(|l| !depths(l)) {
            return Err(format!(
                "placement: {id} opens at {l}, which no answer about depth gives"
            ));
        }
    }
    Ok(t)
}

impl Table {
    pub fn question(&self, id: &str) -> Option<&Question> {
        self.questions.iter().find(|q| q.id == id)
    }

    /// The starting point for some answers; a question left out takes its
    /// default, and so does an answer the table does not have.
    pub fn place(&self, given: &Answers) -> Placement {
        let mut score: BTreeMap<&str, i64> = BTreeMap::new();
        let mut p = Placement {
            answers: Answers::new(),
            given: vec![],
            persona: self.tie.clone(),
            name: String::new(),
            level: "outcome".into(),
            start: self.levels.get("L0").cloned().into_iter().collect(),
            path: String::new(),
            path_title: String::new(),
            words: String::new(),
            toolchain: None,
            example: None,
            offer: None,
            status: None,
            note: None,
            reasons: vec![],
        };
        for q in &self.questions {
            let said = given.get(&q.id).and_then(|a| q.answer(a));
            let Some(a) = said.or_else(|| q.answer(&q.default)) else {
                continue;
            };
            p.answers.insert(q.id.clone(), a.id.clone());
            if said.is_some() {
                p.given.push(q.id.clone());
                // a reason is something the person said, never a default
                if !a.because.is_empty() {
                    p.reasons.push(a.because.clone());
                }
            }
            for (persona, w) in &a.weights {
                *score.entry(persona).or_default() += w;
            }
            if let Some(l) = &a.level {
                p.level = l.clone();
            }
            if a.toolchain.is_some() {
                p.toolchain = a.toolchain.clone();
            }
            // Explore needs nothing. Converse needs an assistant.
            if a.assistant {
                p.start.extend(self.levels.get("L1").cloned());
            }
        }
        // The highest sum wins; a tie, or no weight at all, goes to the table's tie.
        let best = score.values().copied().max().unwrap_or(0);
        let mut top = score.iter().filter(|(_, s)| best > 0 && **s == best);
        if let (Some((id, _)), None) = (top.next(), top.next()) {
            p.persona = id.to_string();
        }
        if let Some(who) = self.personas.get(&p.persona) {
            p.name = who.name.clone();
            p.path = who.path.clone();
            p.path_title = self.paths.get(&who.path).cloned().unwrap_or_default();
            p.words = who.words.clone();
            p.example = who.example.clone();
            p.offer = who.offer.clone();
            p.status = who.status.clone();
            p.note = who.note.clone();
            if let (Some(l), false) = (&who.level, p.asked_depth()) {
                p.level = l.clone();
            }
        }
        p
    }

    /// The answers a link's fragment carries. Unknown questions and answers
    /// are dropped, never trusted.
    pub fn parse(&self, hash: &str) -> Answers {
        let hash = hash.strip_prefix('#').unwrap_or(hash);
        let raw = hash
            .split('&')
            .find_map(|p| p.strip_prefix("place="))
            .unwrap_or("")
            .replace("%3A", ":")
            .replace("%3a", ":")
            .replace("%2C", ",")
            .replace("%2c", ",");
        raw.split(',')
            .take(16)
            .filter_map(|pair| pair.split_once(':'))
            .filter(|(q, a)| self.question(q).is_some_and(|q| q.answer(a).is_some()))
            .map(|(q, a)| (q.to_string(), a.to_string()))
            .collect()
    }

    /// `goal:workflow,depth:built` for the answers given, in the table's
    /// question order.
    pub fn format(&self, answers: &Answers) -> String {
        self.questions
            .iter()
            .filter_map(|q| {
                let a = q.answer(answers.get(&q.id)?)?;
                Some(format!("{}:{}", q.id, a.id))
            })
            .collect::<Vec<_>>()
            .join(",")
    }
}

impl Placement {
    /// Whether the person said how much of the inside to show.
    pub fn asked_depth(&self) -> bool {
        self.given.iter().any(|q| q == "depth")
    }

    /// What opening something from the start screen shows: the workbench only
    /// for who asked to see how it is built, or the math. A starting point
    /// that would open deeper by itself (a contract) does not: this app's
    /// workbench has no answer on it, and "open it and see why" promises one.
    pub fn opens(&self) -> Level {
        if self.asked_depth() {
            Level::for_depth(&self.level)
        } else {
            Level::Outcome
        }
    }

    /// The two lines a person reads, as pflow.xyz writes them. `level` is the
    /// depth shown now, which may not be the one the placement chose.
    pub fn chip(&self, level: &str) -> (String, String) {
        let line = format!(
            "Start here: {}   ·   Path: {}   ·   Words: {}   ·   Depth: {level}",
            self.start.join(", then "),
            self.path_title,
            self.words
        );
        let because = if self.reasons.is_empty() {
            "Because: nothing is answered yet, so this is where everyone starts.".into()
        } else {
            format!("Because: {}.", self.reasons.join("; "))
        };
        (line, because)
    }
}
