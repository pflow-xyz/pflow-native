//! The first screen: a person who has nothing remembered and opens nothing
//! gets the start screen, in words that need no modelling background; a
//! remembered layout, a file and a command line see what they always saw.

use std::collections::BTreeMap;

use eframe::egui;
use pflow_native::modelcontent::{painted, Painted};
use pflow_native::{App, Options};
use pflow_native_core::{Level, Step};
use serde_json::json;

#[path = "../../core/tests/support/model_terms.rs"]
mod model_terms;
use model_terms::terms_in;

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

fn draw(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) -> Vec<Painted> {
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::Vec2::new(1400.0, 900.0),
        )),
        events,
        ..Default::default()
    };
    let out = ctx.run_ui(raw, |ui| app.draw(ui));
    let mut texts = vec![];
    out.shapes
        .iter()
        .for_each(|s| painted(&s.shape, &mut texts));
    out.drop_without_applying_deltas();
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
    let ctx = egui::Context::default();
    draw(app, &ctx, vec![]);
    let at = draw(app, &ctx, vec![])
        .into_iter()
        .find(|p| p.text == label)
        .unwrap_or_else(|| panic!("no {label:?} on the screen"))
        .pos
        + egui::vec2(4.0, 6.0);
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    draw(app, &ctx, vec![egui::Event::PointerMoved(at)]);
    draw(app, &ctx, vec![button(true)]);
    draw(app, &ctx, vec![button(false)]);
    draw(app, &ctx, vec![]);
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
        "Coffee shop",
        "Open it",
        "not in this app yet",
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

#[test]
fn opening_the_example_shows_it_on_the_workbench() {
    let mut a = fresh();
    a.follow_open();
    click(&mut a, "Open it");
    assert!(
        a.sess.doc.places.iter().any(|p| p.id == "CoffeeBeans"),
        "the coffee shop is open"
    );
    a.follow_open();
    assert!(!a.at_start());
    let texts = shown(&mut a);
    assert!(has(&texts, "File") && has(&texts, "Inspector") || has(&texts, "Net"));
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
