//! What the start screen and the answer page share: one centered column, type
//! a person reads at arm's length, and one button that stands out.

use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, TextStyle, Vec2};
use pflow_native_core::Step;
use serde_json::Value;

/// The column's width where there is room for it.
const COLUMN: f32 = 720.0;
/// Kept free at both sides of a window narrower than that.
const MARGIN: f32 = 28.0;
const ACCENT: Color32 = Color32::from_rgb(37, 99, 235);

pub enum Act {
    Run(Step),
    /// Pick a file, then open it.
    OpenFile,
}

pub fn run(command: &str, args: Value) -> Act {
    Act::Run(Step {
        command: command.into(),
        args,
    })
}

/// Draws `body` in the centered column of a page that scrolls when it is
/// longer than the window.
pub fn page(ui: &mut egui::Ui, id: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::CentralPanel::default().show(ui, |ui| {
        egui::ScrollArea::vertical()
            .id_salt(id)
            .auto_shrink(false)
            .show(ui, |ui| {
                let room = ui.available_width();
                let width = COLUMN.min(room - 2.0 * MARGIN).max(240.0);
                ui.horizontal_top(|ui| {
                    ui.add_space((room - width) / 2.0);
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        type_sizes(ui);
                        ui.add_space(28.0);
                        body(ui);
                        ui.add_space(32.0);
                    });
                });
            });
    });
}

fn type_sizes(ui: &mut egui::Ui) {
    let style = ui.style_mut();
    for (kind, size) in [
        (TextStyle::Heading, 28.0),
        (TextStyle::Body, 16.0),
        (TextStyle::Button, 16.0),
        (TextStyle::Small, 13.5),
        (TextStyle::Monospace, 13.5),
    ] {
        let family = match kind {
            TextStyle::Monospace => egui::FontFamily::Monospace,
            _ => egui::FontFamily::Proportional,
        };
        style.text_styles.insert(kind, FontId::new(size, family));
    }
    // plain text as clear as a page of print: egui's own is a caption's grey
    style.visuals.widgets.noninteractive.fg_stroke.color = if style.visuals.dark_mode {
        Color32::from_gray(222)
    } else {
        Color32::from_gray(32)
    };
    if !style.visuals.dark_mode {
        style.visuals.hyperlink_color = ACCENT;
    }
    style.spacing.item_spacing = Vec2::new(10.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.interact_size.y = 34.0;
}

/// A heading of a part of the page.
pub fn part(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(19.0).strong());
}

/// The one thing the page suggests.
pub fn primary(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = Vec2::new(30.0, 10.0);
        ui.add(egui::Button::new(RichText::new(text).size(17.0).color(Color32::WHITE)).fill(ACCENT))
    })
    .inner
}

/// A framed part of the page, as wide as the column.
pub fn card(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::group(ui.style())
        .inner_margin(18.0)
        .corner_radius(8.0)
        .fill(ui.visuals().faint_bg_color)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            body(ui);
        });
}

/// A label on the left and a control on the right, each in its own column.
/// The label wraps rather than push the control out of line.
pub fn row(ui: &mut egui::Ui, left: f32, label: &str, control: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(left, ui.spacing().interact_size.y),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_width(left);
                ui.add(egui::Label::new(label).wrap());
            },
        );
        control(ui);
    });
}
