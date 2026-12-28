//! The start screen, the app's outcome level: what this is, four questions
//! that can all be skipped, and one thing to open first. It draws
//! `guide.place`'s data (pflow_native_core::placement, pflow.xyz's own table)
//! and queues commands like every other view.
//!
//! An example opens on its answer page (`answer.rs`) unless the person asked
//! to see how things are built; a file opens in the workbench, and the screen
//! says so. The browser build has no answer pages (pflow.xyz has its own):
//! there an example opens in the workbench too.
//!
//! Nobody has to know what a Petri net is to read it, so none of its words may
//! be one of the model level's (`tests/start_screen.rs` reads what it paints).

use eframe::egui::{self, RichText};
use pflow_native_core::{placement, Level, Session};
use serde_json::json;

use crate::plain::{card, page, part, primary, row, run, Act};

/// An example as the screen lists it. The question is empty where this build
/// has no answer page for it.
struct Entry {
    id: String,
    title: String,
    question: &'static str,
}

#[cfg(not(target_arch = "wasm32"))]
fn entries() -> Vec<Entry> {
    pflow_native_core::answers::examples()
        .iter()
        .map(|e| Entry {
            id: e.id.clone(),
            title: e.title.clone(),
            question: e.question(),
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
fn entries() -> Vec<Entry> {
    pflow_native_core::commands::file::EXAMPLES
        .iter()
        .map(|(id, _)| Entry {
            id: id.to_string(),
            title: id.replace('-', " "),
            question: "",
        })
        .collect()
}

/// Opens an example the way the person asked to see things.
fn open(e: &Entry, answer: bool) -> Act {
    if answer && !e.question.is_empty() {
        run("guide.answer", json!({ "example": e.id, "show": true }))
    } else {
        run("file.open_example", json!({ "name": e.id }))
    }
}

pub fn panel(sess: &Session, files: bool, failed: Option<&str>, ui: &mut egui::Ui) -> Vec<Act> {
    let mut acts = vec![];
    let table = placement::table();
    let here = table.place(&sess.placement);
    let (line, because) = here.chip(here.opens().name());
    let entries = entries();
    let answers = here.opens() == Level::Outcome && entries.iter().any(|e| !e.question.is_empty());
    page(ui, "start", |ui| {
        ui.heading("See whether a system holds up, before you build it");
        ui.label(
            "Open a system and an engine answers: can it get stuck, what always adds up, \
             what happens over time. Everything runs on this computer and can be run again.",
        );
        if let Some(e) = failed {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        ui.add_space(14.0);

        part(ui, "Four quick questions (skip any)");
        let pick_width = 340.0_f32.min(ui.available_width() / 2.0);
        let left = ui.available_width() - pick_width - ui.spacing().item_spacing.x;
        for q in &table.questions {
            let now = sess.placement.get(&q.id).and_then(|a| q.answer(a));
            row(ui, left, &q.text, |ui| {
                egui::ComboBox::from_id_salt(("start", &q.id))
                    .width(pick_width)
                    .selected_text(now.map_or("Skip", |a| a.text.as_str()))
                    .show_ui(ui, |ui| {
                        let mut pick = |ui: &mut egui::Ui, on, id: &str, text: &str| {
                            if ui.selectable_label(on, text).clicked() && !on {
                                let mut args = serde_json::Map::new();
                                args.insert(q.id.clone(), json!(id));
                                acts.push(run("guide.place", args.into()));
                                // an answer about depth is about what opens
                                // next: the questions stay up
                                acts.push(run("view.start", json!(null)));
                            }
                        };
                        pick(ui, now.is_none(), "", "Skip");
                        for a in &q.answers {
                            pick(ui, now.is_some_and(|n| n.id == a.id), &a.id, &a.text);
                        }
                    });
            });
        }
        ui.add_space(14.0);

        card(ui, |ui| {
            ui.label(because);
            let suggested = here.example.as_ref();
            if let Some(e) = suggested.and_then(|id| entries.iter().find(|e| e.id == *id)) {
                ui.add_space(4.0);
                part(ui, &e.title);
                if let Some(offer) = &here.offer {
                    ui.label(offer);
                }
                ui.add_space(4.0);
                if primary(ui, "Open it").clicked() {
                    acts.push(open(e, answers));
                }
            }
            if let Some(note) = &here.note {
                ui.label(note);
            }
            ui.add_space(4.0);
            ui.label(RichText::new(line).small().weak());
        });
        ui.add_space(14.0);

        ui.horizontal(|ui| {
            if files && ui.button("Open a file…").clicked() {
                acts.push(Act::OpenFile);
            }
            if ui.button("Go to the workbench").clicked() {
                acts.push(run("view.set", json!({ "level": "model" })));
            }
        });
        ui.label(
            RichText::new(if answers {
                "An example opens on its answer. A file opens in the workbench, which shows how \
                 it is built. View > Start Screen brings you back here."
            } else {
                "Everything opens in the workbench, which shows how it is built. View > Start \
                 Screen brings you back here."
            })
            .small()
            .weak(),
        );
        ui.add_space(14.0);

        part(ui, "Other examples");
        ui.spacing_mut().interact_size.y = 22.0;
        ui.spacing_mut().item_spacing.y = 5.0;
        for e in entries
            .iter()
            .filter(|e| here.example.as_ref() != Some(&e.id))
        {
            ui.horizontal(|ui| {
                let title = egui::vec2(190.0, 22.0);
                let across = egui::Layout::left_to_right(egui::Align::Center);
                let link = ui.allocate_ui_with_layout(title, across, |ui| {
                    ui.set_width(title.x);
                    ui.link(&e.title)
                });
                ui.weak(e.question);
                if link.inner.clicked() {
                    acts.push(open(e, answers));
                }
            });
        }
    });
    acts
}
