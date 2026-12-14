use crate::{
    app::App,
    helpers::progress_fraction,
    pages::icons::{ArrowDirection, arrow_button},
};
use eframe::egui;

pub(super) fn show(app: &mut App, ui: &mut egui::Ui) {
    ui.heading("Downloads");
    ui.horizontal(|ui| {
        if ui
            .button(if app.queue_paused {
                "Resume queue"
            } else {
                "Pause after active download"
            })
            .clicked()
        {
            app.toggle_queue_pause();
        }
        if ui.button("Open log viewer").clicked() {
            app.open_logs();
        }
    });
    if app.downloads.is_empty() {
        ui.label("No active or queued downloads");
    }
    let mut cancel_id = None;
    let mut move_request = None;
    for entry in &app.downloads {
        super::video_card(ui, |ui| {
            super::video_header(ui, &entry.title, &entry.url, None, false, |ui| {
                if entry.status == "Queued" {
                    if arrow_button(
                        ui,
                        ArrowDirection::Down,
                        app.can_move_download(entry.id, 1),
                        "Move down",
                    )
                    .clicked()
                    {
                        move_request = Some((entry.id, 1));
                    }
                    if arrow_button(
                        ui,
                        ArrowDirection::Up,
                        app.can_move_download(entry.id, -1),
                        "Move up",
                    )
                    .clicked()
                    {
                        move_request = Some((entry.id, -1));
                    }
                }
                if entry.status != "Queued"
                    && entry.status != "Cancelling…"
                    && ui.button("Cancel").clicked()
                {
                    cancel_id = Some(entry.id);
                }
                ui.strong(&entry.status);
            });
            if entry.status == "Queued" {
                ui.label("Waiting for the previous download to finish");
            } else {
                ui.add(
                    egui::ProgressBar::new(progress_fraction(&entry.progress))
                        .text(&entry.progress),
                );
                ui.horizontal(|ui| {
                    if !entry.speed.is_empty() {
                        ui.label(format!("Speed: {}", entry.speed));
                    }
                    if !entry.eta.is_empty() {
                        ui.label(format!("ETA: {}", entry.eta));
                    }
                });
            }
        });
    }
    if let Some(id) = cancel_id {
        app.cancel_download(id);
    }
    if let Some((id, offset)) = move_request {
        app.move_download(id, offset);
    }
}
