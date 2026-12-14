mod downloads;
mod history;
mod icons;
mod logs;
mod options;
mod staging;

use crate::{app::App, model::Page};
use eframe::egui;

fn video_card(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    ui.group(|ui| {
        // Leave space for panel margins, the group frame and scrolling at 820 points.
        ui.set_width(ui.available_width().min(780.0));
        contents(ui);
    })
    .response
}

fn video_header(
    ui: &mut egui::Ui,
    title: &str,
    url: &str,
    ready: Option<bool>,
    in_history: bool,
    controls: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal(|ui| {
        if let Some(ready) = ready {
            icons::status_icon(ui, ready);
        }
        // Place controls from the right edge first so text wraps in the remaining space.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            controls(ui);
            ui.vertical(|ui| {
                if !title.is_empty() {
                    ui.add(egui::Label::new(egui::RichText::new(title).strong()).wrap());
                }
                ui.add(egui::Label::new(url).wrap());
                if in_history {
                    ui.colored_label(egui::Color32::YELLOW, "⚠ Already in download history");
                }
            });
        });
    });
}

pub(crate) fn show(app: &mut App, page: &Page, ui: &mut egui::Ui) {
    match page {
        Page::Staging => staging::show(app, ui),
        Page::Downloads => downloads::show(app, ui),
        Page::History => history::show(app, ui),
        Page::Options => options::show(app, ui),
        Page::Logs => logs::show(app, ui),
    }
}

#[test]
fn video_cards_fit_minimum_window_and_align_controls() {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(820.0, 600.0),
        )),
        ..Default::default()
    };
    let _ = egui::Context::default().run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let bounds = ui.max_rect();
            let mut reference = None;
            for ready in [Some(true), None] {
                for length in [1, 200] {
                    let card = video_card(ui, |ui| {
                        let right = ui.max_rect().right();
                        video_header(
                            ui,
                            &"W".repeat(length),
                            &"x".repeat(length),
                            ready,
                            false,
                            |ui| {
                                let button = ui.button("Remove");
                                assert!((button.rect.right() - right).abs() < 0.5);
                            },
                        );
                    });
                    assert!(card.rect.right() <= bounds.right());
                    assert_eq!(
                        *reference.get_or_insert(card.rect.x_range()),
                        card.rect.x_range()
                    );
                }
            }
        });
    });
}
