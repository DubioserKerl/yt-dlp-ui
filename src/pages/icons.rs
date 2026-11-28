use eframe::egui;

pub(super) enum ArrowDirection {
    Up,
    Down,
}

pub(super) fn status_icon(ui: &mut egui::Ui, ready: bool) {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
    let painter = ui.painter();
    let color = if ready {
        egui::Color32::from_rgb(92, 190, 135)
    } else {
        egui::Color32::from_rgb(235, 92, 78)
    };

    if ready {
        painter.circle_stroke(rect.center(), 7.0, egui::Stroke::new(1.8_f32, color));
        painter.line_segment(
            [
                rect.center() + egui::vec2(-3.5, 0.0),
                rect.center() + egui::vec2(-1.0, 2.5),
            ],
            egui::Stroke::new(1.8_f32, color),
        );
        painter.line_segment(
            [
                rect.center() + egui::vec2(-1.0, 2.5),
                rect.center() + egui::vec2(4.0, -3.0),
            ],
            egui::Stroke::new(1.8_f32, color),
        );
        response.on_hover_text("Ready");
    } else {
        let top = egui::pos2(rect.center().x, rect.top() + 2.0);
        let left = egui::pos2(rect.left() + 2.0, rect.bottom() - 2.0);
        let right = egui::pos2(rect.right() - 2.0, rect.bottom() - 2.0);
        painter.add(egui::Shape::convex_polygon(
            vec![top, right, left],
            egui::Color32::TRANSPARENT,
            egui::Stroke::new(1.8_f32, color),
        ));
        painter.line_segment(
            [
                rect.center() + egui::vec2(0.0, -3.0),
                rect.center() + egui::vec2(0.0, 1.5),
            ],
            egui::Stroke::new(1.8_f32, color),
        );
        painter.circle_filled(rect.center() + egui::vec2(0.0, 4.0), 1.0, color);
        response.on_hover_text("Failed");
    }
}

pub(super) fn arrow_button(
    ui: &mut egui::Ui,
    direction: ArrowDirection,
    enabled: bool,
    tooltip: &str,
) -> egui::Response {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(28.0, 26.0), sense);

    if enabled {
        let visuals = &ui.visuals().widgets;
        let fill = if response.is_pointer_button_down_on() {
            visuals.active.bg_fill
        } else if response.hovered() {
            visuals.hovered.bg_fill
        } else {
            visuals.inactive.bg_fill
        };
        ui.painter().rect_filled(rect, 4.0, fill);
        ui.painter().rect_stroke(
            rect,
            4.0,
            visuals.inactive.bg_stroke,
            egui::StrokeKind::Inside,
        );
    }

    let color = if enabled {
        ui.visuals().text_color()
    } else {
        ui.visuals().weak_text_color()
    };
    let center = rect.center();
    let (tip, base_y) = match direction {
        ArrowDirection::Up => (center.y - 6.0, center.y + 5.0),
        ArrowDirection::Down => (center.y + 6.0, center.y - 5.0),
    };
    ui.painter().line_segment(
        [egui::pos2(center.x, base_y), egui::pos2(center.x, tip)],
        egui::Stroke::new(1.8_f32, color),
    );
    let head_delta = if matches!(direction, ArrowDirection::Up) {
        1.0
    } else {
        -1.0
    };
    ui.painter().line_segment(
        [
            egui::pos2(center.x, tip),
            egui::pos2(center.x - 4.0, tip + 4.0 * head_delta),
        ],
        egui::Stroke::new(1.8_f32, color),
    );
    ui.painter().line_segment(
        [
            egui::pos2(center.x, tip),
            egui::pos2(center.x + 4.0, tip + 4.0 * head_delta),
        ],
        egui::Stroke::new(1.8_f32, color),
    );

    response.on_hover_text(tooltip)
}
