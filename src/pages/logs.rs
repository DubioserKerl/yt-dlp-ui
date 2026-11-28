use crate::app::App;
use eframe::egui;
use std::collections::BTreeMap;

pub(super) fn show(app: &mut App, ui: &mut egui::Ui) {
    ui.heading("Download log");
    ui.horizontal(|ui| {
        ui.label("Search");
        ui.text_edit_singleline(&mut app.log_filter);
        if ui.button("Clear log").clicked() {
            app.logs.clear();
            app.selected_log_text = None;
        }
    });
    if app.logs.is_empty() {
        ui.label("No download output yet");
        return;
    }

    let search = app.log_filter.to_lowercase();
    let mut grouped = BTreeMap::<u64, Vec<String>>::new();
    for line in &app.logs {
        if let Some((id, text)) = split_log_line(line) {
            if search.is_empty() || text.to_lowercase().contains(&search) {
                grouped.entry(id).or_default().push(text.to_string());
            }
        }
    }
    let newest_id = app
        .logs
        .iter()
        .filter_map(|line| split_log_line(line).map(|(id, _)| id))
        .max();

    if grouped.is_empty() {
        ui.label("No log lines match this search");
        return;
    }

    egui::ScrollArea::vertical()
        .max_height(650.0)
        .show(ui, |ui| {
            for (id, lines) in grouped.iter().rev() {
                egui::CollapsingHeader::new(format!("Download #{id} ({} lines)", lines.len()))
                    .id_salt(("download-log", id))
                    .default_open(Some(*id) == newest_id)
                    .show(ui, |ui| {
                        for (index, line) in lines.iter().enumerate() {
                            let mut text = line.clone();
                            let output = egui::TextEdit::multiline(&mut text)
                                .font(egui::FontId::monospace(13.0))
                                .desired_rows(1)
                                .desired_width(ui.available_width())
                                .frame(false)
                                .id(egui::Id::new(("download-log-line", id, index)))
                                .show(ui);
                            let selection = output
                                .cursor_range
                                .filter(|range| !range.is_empty())
                                .map(|range| range.slice_str(&text).to_string());
                            if let Some(selection) = selection {
                                app.selected_log_text = Some((*id, line.clone(), selection));
                            } else if output.response.clicked_by(egui::PointerButton::Primary) {
                                app.selected_log_text = None;
                            }
                            let selected = app
                                .selected_log_text
                                .as_ref()
                                .filter(|(selected_id, selected_line, _)| {
                                    selected_id == id && selected_line == line
                                })
                                .map(|(_, _, selected_text)| selected_text.clone());
                            output.response.context_menu(|ui| {
                                if ui
                                    .add_enabled(
                                        selected.is_some(),
                                        egui::Button::new("Copy selected text"),
                                    )
                                    .clicked()
                                {
                                    if let Some(text) = &selected {
                                        ui.ctx().copy_text(text.clone());
                                    }
                                    ui.close_menu();
                                }
                            });
                        }
                    });
            }
        });
}

fn split_log_line(line: &str) -> Option<(u64, &str)> {
    let rest = line.strip_prefix('[')?;
    let (id, text) = rest.split_once("] ")?;
    Some((id.parse().ok()?, text))
}
