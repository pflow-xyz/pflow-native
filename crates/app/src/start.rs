//! The start screen, the app's outcome level: what this is, four questions
//! that can all be skipped, and one thing to open first. It draws
//! `guide.place`'s data (pflow_native_core::placement, pflow.xyz's own table)
//! and queues commands like every other view.
//!
//! Nobody has to know what a Petri net is to read it, so none of its words may
//! be one of the model level's (`tests/start_screen.rs` reads what it paints).
//!
//! What pflow.xyz has at this level and this app does not: an answer page per
//! example (its question, the engine's verdict in a sentence, the run that
//! shows it). Opening something goes to the workbench, and the screen says so.

use eframe::egui;
use pflow_native_core::commands::file::EXAMPLES;
use pflow_native_core::{placement, Session, Step};
use serde_json::json;

pub enum Act {
    Run(Step),
    /// Pick a file, then open it.
    OpenFile,
}

fn run(command: &str, args: serde_json::Value) -> Act {
    Act::Run(Step {
        command: command.into(),
        args,
    })
}

/// An example's id as a title.
fn title(id: &str) -> String {
    match id {
        "sir" => "Epidemic".into(),
        "usdc-bridge" => "USDC bridge".into(),
        _ => {
            let words = id.replace('-', " ");
            let mut c = words.chars();
            c.next()
                .map(|f| f.to_uppercase().chain(c).collect())
                .unwrap_or_default()
        }
    }
}

pub fn panel(sess: &Session, files: bool, failed: Option<&str>, ui: &mut egui::Ui) -> Vec<Act> {
    let mut acts = vec![];
    let table = placement::table();
    let here = table.place(&sess.placement);
    let (line, because) = here.chip(sess.view.settings.level.name());
    egui::CentralPanel::default().show(ui, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.set_max_width(680.0);
            ui.add_space(24.0);
            ui.heading("See whether a system holds up, before you build it");
            ui.add_space(4.0);
            ui.label(
                "Open a system and an engine answers: can it get stuck, what always adds up, \
                 what happens over time. Everything runs on this computer and can be run again.",
            );
            if let Some(e) = failed {
                ui.add_space(8.0);
                ui.colored_label(egui::Color32::from_rgb(220, 60, 60), e);
            }
            ui.add_space(16.0);
            ui.group(|ui| {
                ui.strong(line);
                ui.weak(because);
            });
            ui.add_space(12.0);
            ui.strong("Four quick questions (skip any)");
            for q in &table.questions {
                let now = sess.placement.get(&q.id).and_then(|a| q.answer(a));
                ui.horizontal(|ui| {
                    ui.label(&q.text);
                    egui::ComboBox::from_id_salt(("start", &q.id))
                        .width(260.0)
                        .selected_text(now.map_or("Skip", |a| a.text.as_str()))
                        .show_ui(ui, |ui| {
                            let mut pick = |ui: &mut egui::Ui, on, id: &str, text: &str| {
                                if ui.selectable_label(on, text).clicked() && !on {
                                    let mut args = serde_json::Map::new();
                                    args.insert(q.id.clone(), json!(id));
                                    acts.push(run("guide.place", args.into()));
                                }
                            };
                            pick(ui, now.is_none(), "", "Skip");
                            for a in &q.answers {
                                pick(ui, now.is_some_and(|n| n.id == a.id), &a.id, &a.text);
                            }
                        });
                });
            }
            ui.add_space(16.0);
            if let (Some(id), Some(offer)) = (&here.example, &here.offer) {
                ui.group(|ui| {
                    ui.strong(title(id));
                    ui.label(offer);
                    if ui.button("Open it").clicked() {
                        acts.push(run("file.open_example", json!({ "name": id })));
                    }
                });
            }
            if let Some(note) = &here.note {
                ui.label(note);
            }
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("Other examples:");
                for (id, _) in EXAMPLES {
                    if here.example.as_deref() != Some(*id) && ui.link(title(id)).clicked() {
                        acts.push(run("file.open_example", json!({ "name": id })));
                    }
                }
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if files && ui.button("Open a file…").clicked() {
                    acts.push(Act::OpenFile);
                }
                if ui.button("Go to the workbench").clicked() {
                    acts.push(run("view.set", json!({ "level": "model" })));
                }
            });
            ui.weak(
                "Opening something shows how it is built. A page with only the answer is not in \
                 this app yet. View > Start Screen brings you back here.",
            );
        });
    });
    acts
}
