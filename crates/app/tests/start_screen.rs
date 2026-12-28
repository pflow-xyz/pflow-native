//! The first screen: a person who has nothing remembered and opens nothing
//! gets the start screen, in words that need no modelling background; a
//! remembered layout, a file and a command line see what they always saw. An
//! example opens on its answer page, in the same words, and both fit a small
//! window and a large one.

use std::collections::BTreeMap;

use eframe::egui;
use pflow_native::modelcontent::{painted, Painted};
use pflow_native::{App, Options};
use pflow_native_core::answers::examples;
use pflow_native_core::{Level, Step, Theme};
use serde_json::json;

#[path = "../../core/tests/support/model_terms.rs"]
mod model_terms;
use model_terms::{outcome_terms_in, terms_in};

#[derive(Default)]
struct Storage(BTreeMap<String, String>);

impl eframe::Storage for Storage {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }
    fn set_string(&mut self, key: &str, value: String) {
        self.0.insert(key.into(), value);
    }
    fn remove_string(&mut self, key: &str) {
        self.0.remove(key);
    }
    fn flush(&mut self) {}
}

/// Taller than either page, so all of it is painted.
const WHOLE: egui::Vec2 = egui::Vec2::new(1400.0, 2600.0);

fn frame(
    app: &mut App,
    ctx: &egui::Context,
    size: egui::Vec2,
    events: Vec<egui::Event>,
) -> Vec<egui::epaint::ClippedShape> {
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
        events,
        ..Default::default()
    };
    let out = ctx.run_ui(raw, |ui| app.draw(ui));
    let shapes = out.shapes.clone();
    out.drop_without_applying_deltas();
    shapes
}

fn draw(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) -> Vec<Painted> {
    let mut texts = vec![];
    for s in frame(app, ctx, WHOLE, events) {
        painted(&s.shape, &mut texts);
    }
    texts
}

fn shown(app: &mut App) -> Vec<String> {
    let ctx = egui::Context::default();
    draw(app, &ctx, vec![]);
    let texts: Vec<String> = draw(app, &ctx, vec![])
        .into_iter()
        .map(|p| p.text)
        .collect();
    assert!(!texts.is_empty(), "nothing was painted");
    texts
}

fn fresh() -> App {
    App::new(Options::default(), None, Some(&Storage::default()))
}

fn has(texts: &[String], needle: &str) -> bool {
    texts.iter().any(|t| t.contains(needle))
}

/// Presses and releases the button painted as `label`.
fn click(app: &mut App, label: &str) {
    click_in(app, &egui::Context::default(), label);
}

fn click_in(app: &mut App, ctx: &egui::Context, label: &str) {
    draw(app, ctx, vec![]);
    let at = draw(app, ctx, vec![])
        .into_iter()
        .find(|p| p.text == label)
        .unwrap_or_else(|| panic!("no {label:?} on the screen"))
        .pos;
    click_at(app, ctx, at);
}

fn click_at(app: &mut App, ctx: &egui::Context, at: egui::Pos2) {
    let at = at + egui::vec2(4.0, 6.0);
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    draw(app, ctx, vec![egui::Event::PointerMoved(at)]);
    draw(app, ctx, vec![button(true)]);
    draw(app, ctx, vec![button(false)]);
    draw(app, ctx, vec![]);
}

#[test]
fn a_first_run_opens_on_the_outcome_level_with_the_placement() {
    let mut a = fresh();
    assert!(a.at_start());
    let texts = shown(&mut a);
    for want in [
        "Start here: Explore",
        "Depth: outcome",
        "Because: nothing is answered yet",
        "What would you like to do?",
        "How much of the inside do you want to see?",
        "Coffee Shop",
        "Open it",
        "An example opens on its answer",
        "A file opens in the workbench",
        "Two Philosophers",
        "Can it get stuck?",
    ] {
        assert!(
            has(&texts, want),
            "{want:?} is not on the screen: {texts:?}"
        );
    }
}

/// Held for every answer to every question, one at a time, and for a mix.
#[test]
fn no_modelling_term_is_on_the_first_screen() {
    let mut places = vec![
        json!({}),
        json!({"goal": "teach", "code": "go", "ai": "claude"}),
    ];
    for q in &pflow_native_core::placement::table().questions {
        places.extend(q.answers.iter().map(|a| json!({ q.id.as_str(): a.id })));
    }
    for args in places {
        let mut a = fresh();
        a.sess.execute("guide.place", args.clone()).unwrap();
        if !a.at_start() {
            continue; // asked to see how it is built
        }
        for t in shown(&mut a) {
            // an example's title is its own name ("Token Supply")
            if examples().iter().any(|e| e.title == t) {
                continue;
            }
            assert_eq!(terms_in(&t), Vec::<String>::new(), "{args}: {t:?}");
        }
    }
    // the same reader finds them on the workbench, so the test can fail
    let mut a = fresh();
    a.run("view.set", json!({"level": "model"}));
    assert!(shown(&mut a).iter().any(|t| !terms_in(t).is_empty()));
}

#[test]
fn a_file_or_a_command_line_opens_the_workbench() {
    let example = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/coffee-shop.json"
    );
    let open = Options {
        open: Some(example.into()),
        ..Options::default()
    };
    assert!(!App::new(open, None, None).at_start());
    let cmd = |command: &str| Options {
        commands: vec![Step {
            command: command.into(),
            args: json!(null),
        }],
        ..Options::default()
    };
    assert!(!App::new(cmd("view.fit"), None, None).at_start());
    assert!(App::new(cmd("view.start"), None, None).at_start());
}

/// Settings saved before there was a level have none: the workbench, laid out
/// as it was left, with the document that was open.
#[test]
fn a_remembered_layout_is_as_it_was_left() {
    use eframe::App as _;
    let mut st = Storage::default();
    let mut a = fresh();
    a.run(
        "view.set",
        json!({"level": "model", "json_pane": true, "inspector": false}),
    );
    a.run("file.open_example", json!({"name": "tic-tac-toe"}));
    let doc = a.sess.doc.clone();
    a.save(&mut st);

    let key = "pflow-native/settings";
    let mut old: serde_json::Value = serde_json::from_str(&st.0[key]).unwrap();
    old.as_object_mut().unwrap().remove("level");
    st.0.insert(key.into(), old.to_string());

    let b = App::new(Options::default(), None, Some(&st));
    assert!(!b.at_start());
    let s = b.sess.view.settings;
    assert!(s.json_pane && !s.inspector && s.level == Level::Model);
    assert_eq!(b.sess.doc, doc);

    // left on the start screen, it opens there; a file still wins
    a.run("view.start", json!(null));
    a.save(&mut st);
    assert!(App::new(Options::default(), None, Some(&st)).at_start());
    let open = Options {
        open: Some(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/sir.json").into()),
        ..Options::default()
    };
    assert!(!App::new(open, None, Some(&st)).at_start());
}

/// The sentence before the row of short answers: what a person said, first.
#[test]
fn the_reason_comes_before_the_line_of_codes() {
    let mut a = fresh();
    a.run(
        "guide.place",
        json!({"goal": "contract", "depth": "answer", "code": "none"}),
    );
    let ctx = egui::Context::default();
    draw(&mut a, &ctx, vec![]);
    let texts = draw(&mut a, &ctx, vec![]);
    let y = |needle: &str| {
        let t = texts.iter().find(|t| t.text.contains(needle));
        t.unwrap_or_else(|| panic!("no {needle:?}")).pos.y
    };
    assert!(y("Because: you want a contract you can trust") < y("Words: build"));
    assert!(y("Token Supply") < y("Words: build"));
}

#[test]
fn open_it_answers_the_question_and_leaves_the_open_net_alone() {
    let mut a = fresh();
    a.follow_open();
    let (doc, results) = (a.sess.doc.clone(), a.sess.artifacts.len());
    click(&mut a, "Open it");
    a.follow_open();
    a.follow_open();
    assert!(a.at_start(), "not the workbench");
    assert_eq!((&a.sess.doc, a.sess.artifacts.len()), (&doc, results));
    let texts = shown(&mut a);
    for want in [
        "Coffee Shop",
        "Can it get stuck?",
        "No.",
        "It never gets stuck",
        "What was checked",
        "The engine checked all 2,706 situations",
        "This is about the model as drawn",
        "What the engine said",
        "See how it is built",
        "Back to the start screen",
    ] {
        assert!(has(&texts, want), "{want:?} is not on the page: {texts:?}");
    }

    click(&mut a, "Back to the start screen");
    assert!(a.at_start() && a.sess.answer.is_none());
    assert!(has(&shown(&mut a), "Four quick questions"));

    click(&mut a, "Open it");
    click(&mut a, "See how it is built");
    a.follow_open();
    assert!(!a.at_start() && a.sess.answer.is_none());
    assert!(a.sess.doc.places.iter().any(|p| p.id == "CoffeeBeans"));
    let texts = shown(&mut a);
    assert!(has(&texts, "File") && has(&texts, "Inspector") || has(&texts, "Net"));
}

/// Every example's page: its question and its answer are painted, in no word
/// of the model level but the model's own names, and the engine's own result
/// is there, closed.
#[test]
fn every_answer_page_is_in_plain_words() {
    for e in examples() {
        let mut a = fresh();
        a.run("guide.answer", json!({"example": e.id, "show": true}));
        let p = a.sess.answer.clone().expect("the page is up");
        let mut own = a.sess.fork();
        own.execute("file.open_example", json!({"name": e.id}))
            .unwrap();
        let ids = own.doc.places.iter().map(|p| (&p.id, &p.label));
        let ids = ids.chain(own.doc.transitions.iter().map(|t| (&t.id, &t.label)));
        let mut names: Vec<String> = ids
            .flat_map(|(id, label)| {
                [
                    id.replace('_', " "),
                    id.clone(),
                    label.clone().unwrap_or_default(),
                ]
            })
            .filter(|n| !n.is_empty())
            .chain([e.title.clone()])
            .collect();
        names.sort_by_key(|n| std::cmp::Reverse(n.len()));

        let texts = shown(&mut a);
        assert!(
            has(&texts, e.question()) && has(&texts, &e.title),
            "{}",
            e.id
        );
        for part in &p.answers {
            for want in [&part.lead, &part.say, &part.why, &part.how, &part.left]
                .into_iter()
                .chain(&part.steps)
            {
                assert!(has(&texts, want), "{}: {want:?} is not painted", e.id);
            }
        }
        for t in &texts {
            let said = names
                .iter()
                .fold(t.clone(), |t, n| t.replace(n.as_str(), "…"));
            assert_eq!(
                outcome_terms_in(&said),
                Vec::<String>::new(),
                "{}: {t:?}",
                e.id
            );
        }
        let first = p.engine[0].step.command.as_str();
        assert!(!has(&texts, first), "{}: the engine's part is closed", e.id);
        let ctx = egui::Context::default();
        click_in(&mut a, &ctx, "What the engine said");
        for _ in 0..30 {
            draw(&mut a, &ctx, vec![]); // it opens over a few frames
        }
        let mut inside = vec![];
        for s in frame(&mut a, &ctx, WHOLE, vec![]) {
            lines(&s.shape, s.clip_rect, &mut inside);
        }
        for l in &inside {
            let (left, right) = ((WHOLE.x - 720.0) / 2.0, (WHOLE.x + 720.0) / 2.0);
            assert!(
                l.rect.left() >= left - 2.0 && l.rect.right() <= right + 2.0,
                "{}: {:?} runs out of the column",
                e.id,
                l.text
            );
        }
        let open: Vec<String> = draw(&mut a, &ctx, vec![])
            .into_iter()
            .map(|p| p.text)
            .collect();
        assert!(has(&open, first), "{}: and opens on it: {open:?}", e.id);
    }
}

/// Asked to see how things are built, a person gets the workbench, and the
/// screen says so. A goal alone does not ask for it.
#[test]
fn who_wants_the_inside_gets_the_workbench() {
    for (answers, place) in [
        (json!({"depth": "built"}), "CoffeeBeans"),
        (json!({"depth": "math"}), "win_x"),
    ] {
        let mut a = fresh();
        a.run("guide.place", answers.clone());
        assert!(!a.at_start(), "an agent's answer about depth is followed");
        a.run("view.start", json!(null));
        assert!(
            has(&shown(&mut a), "Everything opens in the workbench"),
            "{answers}"
        );
        a.follow_open();
        click(&mut a, "Open it");
        a.follow_open();
        assert!(!a.at_start() && a.sess.answer.is_none(), "{answers}");
        assert!(a.sess.doc.places.iter().any(|p| p.id == place), "{answers}");
    }
    let mut a = fresh();
    a.run("guide.place", json!({"goal": "contract"}));
    click(&mut a, "Open it");
    assert!(a.at_start());
    assert!(has(&shown(&mut a), "alice + bob + carol = total supply"));
}

/// Picked in the drop-down, an answer about depth leaves the questions up:
/// the suggested example has not been opened yet.
#[test]
fn choosing_a_depth_on_the_screen_keeps_the_screen() {
    let mut a = fresh();
    let ctx = egui::Context::default();
    draw(&mut a, &ctx, vec![]);
    let skips = draw(&mut a, &ctx, vec![]);
    let second = skips
        .iter()
        .filter(|t| t.text == "Skip")
        .nth(1)
        .unwrap()
        .pos;
    click_at(&mut a, &ctx, second);
    click_in(&mut a, &ctx, "How it is built");
    assert_eq!(a.sess.placement["depth"], "built");
    assert!(a.at_start());
    assert!(has(&shown(&mut a), "Depth: model"));
}

struct Line {
    text: String,
    rect: egui::Rect,
    clip: egui::Rect,
    size: f32,
}

fn lines(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<Line>) {
    match shape {
        egui::Shape::Text(t) if !t.galley.text().trim().is_empty() => out.push(Line {
            text: t.galley.text().into(),
            rect: t.visual_bounding_rect(),
            clip,
            size: t.galley.job.sections[0].format.font_id.size,
        }),
        egui::Shape::Vec(v) => v.iter().for_each(|s| lines(s, clip, out)),
        _ => {}
    }
}

/// Both screens at the three sizes, light and dark: one centered column, no
/// text cut at a side, nothing too small to read, and the end of the page is
/// reached by scrolling.
#[test]
fn both_screens_fit_small_and_large_windows() {
    let mut pages = vec![None];
    pages.extend(examples().iter().map(|e| Some(e.id.as_str())));
    for (w, h) in [(800.0, 600.0), (1280.0, 800.0), (1920.0, 1080.0)] {
        for theme in [Theme::Light, Theme::Dark] {
            for page in &pages {
                let mut a = fresh();
                a.sess.view.settings.theme = theme;
                // the longest answers in the drop-downs
                let long =
                    json!({"goal": "contract", "depth": "answer", "code": "js", "ai": "other"});
                a.run("guide.place", long);
                if let Some(id) = page {
                    a.run("guide.answer", json!({"example": id, "show": true}));
                }
                let at = format!("{page:?} {w}x{h} {theme:?}");
                let ctx = egui::Context::default();
                let size = egui::vec2(w, h);
                frame(&mut a, &ctx, size, vec![]);
                let mut found = vec![];
                for s in frame(&mut a, &ctx, size, vec![]) {
                    lines(&s.shape, s.clip_rect, &mut found);
                }
                assert!(!found.is_empty());
                let column = 720.0_f32.min(w - 56.0);
                let (left, right) = ((w - column) / 2.0, (w + column) / 2.0);
                for l in &found {
                    let (r, c) = (l.rect, l.clip);
                    assert!(
                        r.left() >= left - 2.0 && r.right() <= right + 2.0,
                        "{at}: {:?} is outside the column: {r:?}",
                        l.text
                    );
                    assert!(
                        r.left() >= c.left() - 2.0 && r.right() <= c.right() + 2.0,
                        "{at}: {:?} is cut",
                        l.text
                    );
                    assert!(l.size >= 11.0, "{at}: {:?} is {} points", l.text, l.size);
                }
                // the marks along a chart are smaller, and there are many
                let chart = a.sess.answer.as_ref().is_some_and(|p| p.curve.is_some());
                let body = found.iter().filter(|l| l.size >= 16.0).count();
                assert!(
                    chart || body * 2 > found.len(),
                    "{at}: most of it is at least 16 points"
                );
                assert!(
                    (found.iter().map(|l| l.rect.left()).fold(f32::MAX, f32::min) - left).abs()
                        < 3.0,
                    "{at}: centered"
                );

                let end = if page.is_some() {
                    "Back to the start screen"
                } else {
                    "Go to the workbench"
                };
                let mut seen = false;
                for _ in 0..60 {
                    let over = egui::Event::PointerMoved(egui::pos2(w / 2.0, 40.0));
                    let wheel = egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0.0, -120.0),
                        phase: egui::TouchPhase::Move,
                        source: egui::MouseWheelSource::Unknown,
                        modifiers: Default::default(),
                    };
                    let mut now = vec![];
                    for s in frame(&mut a, &ctx, size, vec![over, wheel]) {
                        lines(&s.shape, s.clip_rect, &mut now);
                    }
                    seen |= now.iter().any(|l| l.text == end && l.rect.bottom() <= h);
                }
                assert!(seen, "{at}: {end:?} is reached by scrolling");
            }
        }
    }
}

/// The four drop-downs start at one x.
#[test]
fn the_questions_and_their_answers_line_up() {
    let mut a = fresh();
    let ctx = egui::Context::default();
    draw(&mut a, &ctx, vec![]);
    let texts = draw(&mut a, &ctx, vec![]);
    let skips: Vec<f32> = texts
        .iter()
        .filter(|t| t.text == "Skip")
        .map(|t| t.pos.x)
        .collect();
    assert_eq!(skips.len(), 4);
    assert!(
        skips.iter().all(|x| (x - skips[0]).abs() < 0.5),
        "{skips:?}"
    );
}

/// What an agent does through the control port is shown, not hidden behind the
/// start screen; reading is not a reason to leave it.
#[test]
fn an_agents_change_leaves_the_start_screen_and_a_query_does_not() {
    let mut a = fresh();
    a.follow_open();
    a.sess.execute("analysis.enabled", json!(null)).ok();
    a.sess.execute("view.get", json!(null)).unwrap();
    a.follow_open();
    assert!(a.at_start());
    a.sess
        .execute("net.add_place", json!({"x": 5, "y": 5}))
        .unwrap();
    a.follow_open();
    assert!(!a.at_start());

    // and so it is on an answer page
    a.run(
        "guide.answer",
        json!({"example": "lost-outro", "show": true}),
    );
    a.follow_open();
    a.sess.execute("guide.answer", json!({})).unwrap();
    a.follow_open();
    assert!(a.at_start() && a.sess.answer.is_some());
    a.sess
        .execute("net.add_place", json!({"x": 9, "y": 9}))
        .unwrap();
    a.follow_open();
    assert!(!a.at_start() && a.sess.answer.is_none());
}

#[test]
fn keys_cannot_edit_a_net_that_is_not_shown() {
    let mut a = fresh();
    a.run("edit.select", json!({"ids": ["S"]}));
    let before = a.sess.doc.clone();
    let ctx = egui::Context::default();
    let press = |key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    draw(
        &mut a,
        &ctx,
        vec![press(egui::Key::Delete), press(egui::Key::Num2)],
    );
    assert_eq!(a.sess.doc, before);
    assert_eq!(a.sess.tool, pflow_native_core::Tool::Select);
}
