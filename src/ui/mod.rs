use eframe::egui::{self, Color32, CornerRadius, Rect, Sense, Stroke, Vec2};

/// Desenha um VU meter vertical segmentado em LED (verde -> amarelo -> vermelho).
pub fn vertical_led_vu(ui: &mut egui::Ui, level: f32, height: f32) {
    let width = 14.0;
    let segments = 24usize;
    let gap = 2.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();

    let seg_h = (height - gap * (segments as f32 - 1.0)) / segments as f32;
    let lit = (level.clamp(0.0, 1.0) * segments as f32).round() as usize;

    for i in 0..segments {
        let from_bottom = i;
        let y_top = rect.bottom() - (from_bottom as f32 + 1.0) * seg_h - from_bottom as f32 * gap;
        let seg_rect = Rect::from_min_size(egui::pos2(rect.left(), y_top), Vec2::new(width, seg_h));

        let ratio = i as f32 / segments as f32;
        let on_color = if ratio > 0.85 {
            Color32::from_rgb(220, 48, 48)
        } else if ratio > 0.65 {
            Color32::from_rgb(235, 185, 35)
        } else {
            Color32::from_rgb(56, 184, 78)
        };

        let color = if i < lit {
            on_color
        } else {
            Color32::from_rgb(218, 222, 228)
        };
        painter.rect_filled(seg_rect, CornerRadius::same(1), color);
    }
}

/// Desenha um VU meter horizontal segmentado em LED para o Master.
pub fn horizontal_led_vu(ui: &mut egui::Ui, level: f32, width: f32) {
    let height = 14.0;
    let segments = 32usize;
    let gap = 2.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();

    let seg_w = (width - gap * (segments as f32 - 1.0)) / segments as f32;
    let lit = (level.clamp(0.0, 1.0) * segments as f32).round() as usize;

    for i in 0..segments {
        let x_left = rect.left() + i as f32 * (seg_w + gap);
        let seg_rect =
            Rect::from_min_size(egui::pos2(x_left, rect.top()), Vec2::new(seg_w, height));

        let ratio = i as f32 / segments as f32;
        let on_color = if ratio > 0.85 {
            Color32::from_rgb(220, 48, 48)
        } else if ratio > 0.65 {
            Color32::from_rgb(235, 185, 35)
        } else {
            Color32::from_rgb(56, 184, 78)
        };

        let color = if i < lit {
            on_color
        } else {
            Color32::from_rgb(218, 222, 228)
        };
        painter.rect_filled(seg_rect, CornerRadius::same(1), color);
    }
}

/// Slider vertical estilo fader de mesa de som.
pub fn vertical_fader(ui: &mut egui::Ui, value: &mut f32, height: f32) -> egui::Response {
    let width = 28.0;
    let (rect, mut response) =
        ui.allocate_exact_size(Vec2::new(width, height), Sense::click_and_drag());

    if (response.dragged() || response.clicked())
        && let Some(pos) = response.interact_pointer_pos()
    {
        let norm = 1.0 - ((pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
        *value = norm;
        response.mark_changed();
    }

    let painter = ui.painter();
    let track_rect = Rect::from_center_size(rect.center(), Vec2::new(4.0, height - 16.0));
    painter.rect_filled(
        track_rect,
        CornerRadius::same(2),
        Color32::from_rgb(198, 204, 212),
    );

    let thumb_y = rect.bottom() - 10.0 - (*value).clamp(0.0, 1.0) * (height - 20.0);
    let thumb_rect =
        Rect::from_center_size(egui::pos2(rect.center().x, thumb_y), Vec2::new(22.0, 14.0));
    painter.rect_filled(
        thumb_rect,
        CornerRadius::same(3),
        Color32::from_rgb(248, 250, 252),
    );
    painter.rect_stroke(
        thumb_rect,
        CornerRadius::same(3),
        Stroke::new(1.2_f32, Color32::from_rgb(130, 140, 152)),
        egui::StrokeKind::Outside,
    );

    response
}

pub fn card_frame(_ui: &egui::Ui) -> egui::Frame {
    egui::Frame::new()
        .fill(Color32::from_rgb(252, 253, 255))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(218, 224, 232)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(12))
}

/// Desenha uma mini waveform de progresso para a faixa em reprodução.
pub fn mini_waveform(ui: &mut egui::Ui, progress: f32, width: f32) {
    let height = 22.0;
    let bars = 48usize;
    let gap = 2.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    let bar_w = ((width - gap * (bars as f32 - 1.0)) / bars as f32).max(1.5);
    let played_bars = (progress.clamp(0.0, 1.0) * bars as f32).round() as usize;

    // Padrão determinístico agradável para a waveform decorativa
    const PATTERN: [f32; 16] = [
        0.35, 0.70, 0.50, 0.90, 0.60, 0.40, 0.85, 0.95, 0.55, 0.75, 0.45, 0.80, 0.65, 0.30, 0.72,
        0.50,
    ];

    for i in 0..bars {
        let amp = PATTERN[i % PATTERN.len()];
        let bar_h = (height * amp).max(4.0);
        let x = rect.left() + i as f32 * (bar_w + gap);
        let y = rect.center().y - bar_h * 0.5;
        let bar_rect = Rect::from_min_size(egui::pos2(x, y), Vec2::new(bar_w, bar_h));
        let color = if i < played_bars {
            Color32::from_rgb(59, 130, 246)
        } else {
            Color32::from_rgb(203, 213, 225)
        };
        painter.rect_filled(bar_rect, CornerRadius::same(1), color);
    }
}
