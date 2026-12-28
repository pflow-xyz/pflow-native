//! An example's answer page: its question, the answer in plain words, how it
//! happens, what was checked, and the engine's own result closed under it. It
//! draws the data of `guide.answer` (pflow_native_core::answers), which was
//! worked out when the page was opened.
//!
//! Like the start screen it uses no modelling word, except inside the closed
//! part, which is the engine's own (`tests/start_screen.rs`).

use eframe::egui::{self, RichText};
use pflow_native_core::answers::{Answer, Page};
use serde_json::json;

use crate::plain::{card, page, part, primary, run, Act};
use crate::views;

pub fn panel(p: &Page, plot: &mut views::ViewState, ui: &mut egui::Ui) -> Vec<Act> {
    let mut acts = vec![];
    page(ui, &p.example, |ui| {
        ui.label(RichText::new(&p.title).weak());
        ui.heading(&p.question);
        ui.add_space(8.0);

        card(ui, |ui| {
            for (i, a) in p.answers.iter().enumerate() {
                if i > 0 {
                    ui.add_space(10.0);
                }
                answer(ui, a, i == 0);
            }
            if let Some(note) = &p.note {
                ui.label(RichText::new(note).size(18.0));
            }
            if let Some(c) = &p.curve {
                ui.add_space(6.0);
                part(ui, &c.title);
                ui.label(RichText::new(&c.axis).small().weak());
                ui.allocate_ui(egui::vec2(ui.available_width(), 300.0), |ui| {
                    views::timeseries(ui, plot, "time", &c.x, &c.series);
                });
            }
        });
        ui.add_space(10.0);

        // when the answer is a run, the run above is what shows it
        let checked = p.answers.iter().filter(|a| !a.why.is_empty());
        for (i, a) in checked.enumerate() {
            if i == 0 {
                part(ui, "What was checked");
            }
            ui.label(&a.why);
        }
        ui.label(&p.about);
        ui.add_space(6.0);

        egui::CollapsingHeader::new("What the engine said")
            .id_salt(("engine", &p.example))
            .show(ui, |ui| {
                for ran in &p.engine {
                    ui.monospace(RichText::new(&ran.step.command).strong());
                    for art in &ran.artifacts {
                        let data = serde_json::to_value(&art.data).unwrap_or_default();
                        views::json_tree(ui, Some(&art.title), &data, 1);
                    }
                }
            });
        ui.add_space(14.0);

        ui.horizontal(|ui| {
            if primary(ui, "See how it is built").clicked() {
                acts.push(run("file.open_example", json!({ "name": p.example })));
                acts.push(run("view.set", json!({ "level": "model" })));
            }
            if ui.button("Back to the start screen").clicked() {
                acts.push(run("view.start", json!(null)));
            }
        });
    });
    acts
}

/// The first answer is the page's; the ones after it add to it.
fn answer(ui: &mut egui::Ui, a: &Answer, first: bool) {
    if !a.lead.is_empty() {
        ui.label(RichText::new(&a.lead).size(30.0).strong());
    }
    if !a.say.is_empty() {
        let size = if first { 19.0 } else { 16.0 };
        ui.label(RichText::new(&a.say).size(size));
    }
    if !a.how.is_empty() {
        ui.add_space(6.0);
        ui.label(&a.how);
        ui.spacing_mut().interact_size.y = 22.0;
        for (i, step) in a.steps.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.weak(format!("{}.", i + 1));
                ui.add(egui::Label::new(step).wrap());
            });
        }
    }
    if !a.left.is_empty() {
        ui.label(&a.left);
    }
}
