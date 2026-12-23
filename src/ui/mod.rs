use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2};

pub const BG_CANVAS: Color32 = Color32::from_rgb(238, 241, 246);
pub const BG_CARD: Color32 = Color32::from_rgb(252, 253, 255);
pub const BG_SUBCARD: Color32 = Color32::from_rgb(248, 250, 252);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(218, 224, 232);

pub fn card_frame(_ui: &egui::Ui) -> egui::Frame {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
}

pub fn sub_card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG_SUBCARD)
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(226, 232, 240)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(8, 10))
}

/// Ponto circular vetorial (substitui ● sem depender de fonte Unicode).
pub fn draw_dot(ui: &mut egui::Ui, color: Color32, radius: f32) {
    let size = radius * 2.0 + 2.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().circle_filled(rect.center(), radius, color);
}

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
            Color32::from_rgb(224, 229, 236)
        };
        painter.rect_filled(seg_rect, CornerRadius::same(1), color);
    }
}

/// Desenha um VU meter horizontal segmentado em LED para o Master.
pub fn horizontal_led_vu(ui: &mut egui::Ui, level: f32, width: f32) {
    let height = 12.0;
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
            Color32::from_rgb(224, 229, 236)
        };
        painter.rect_filled(seg_rect, CornerRadius::same(1), color);
    }
}

/// Slider vertical estilo fader de mesa de som com marcações laterais.
pub fn vertical_fader(ui: &mut egui::Ui, value: &mut f32, height: f32) -> egui::Response {
    let width = 34.0;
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
    let cx = rect.center().x;

    // Marcações de escala laterais
    for tick in 0..=8 {
        let y = rect.top() + 10.0 + (tick as f32 / 8.0) * (height - 20.0);
        let tick_len = if tick % 2 == 0 { 5.0 } else { 3.0 };
        painter.line_segment(
            [Pos2::new(cx - 12.0, y), Pos2::new(cx - 12.0 + tick_len, y)],
            Stroke::new(1.0_f32, Color32::from_rgb(185, 194, 206)),
        );
        painter.line_segment(
            [Pos2::new(cx + 12.0 - tick_len, y), Pos2::new(cx + 12.0, y)],
            Stroke::new(1.0_f32, Color32::from_rgb(185, 194, 206)),
        );
    }

    // Trilho central
    let track_rect = Rect::from_center_size(rect.center(), Vec2::new(4.0, height - 16.0));
    painter.rect_filled(
        track_rect,
        CornerRadius::same(2),
        Color32::from_rgb(188, 196, 208),
    );

    // Knob do fader
    let thumb_y = rect.bottom() - 10.0 - (*value).clamp(0.0, 1.0) * (height - 20.0);
    let thumb_rect = Rect::from_center_size(Pos2::new(cx, thumb_y), Vec2::new(22.0, 14.0));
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
    painter.line_segment(
        [
            Pos2::new(thumb_rect.left() + 4.0, thumb_y),
            Pos2::new(thumb_rect.right() - 4.0, thumb_y),
        ],
        Stroke::new(1.2_f32, Color32::from_rgb(148, 163, 184)),
    );

    response
}

/// Botão circular principal Play/Pause em vetor.
pub fn play_pause_circle_button(ui: &mut egui::Ui, is_playing: bool) -> egui::Response {
    let size = 38.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let painter = ui.painter();
    let bg = if response.hovered() {
        Color32::from_rgb(30, 41, 59)
    } else {
        Color32::from_rgb(15, 23, 42)
    };
    painter.circle_filled(rect.center(), size * 0.5, bg);

    let c = rect.center();
    if is_playing {
        let bar_w = 3.5;
        let bar_h = 13.0;
        painter.rect_filled(
            Rect::from_center_size(Pos2::new(c.x - 4.0, c.y), Vec2::new(bar_w, bar_h)),
            CornerRadius::same(1),
            Color32::WHITE,
        );
        painter.rect_filled(
            Rect::from_center_size(Pos2::new(c.x + 4.0, c.y), Vec2::new(bar_w, bar_h)),
            CornerRadius::same(1),
            Color32::WHITE,
        );
    } else {
        let pts = vec![
            Pos2::new(c.x - 4.0, c.y - 7.0),
            Pos2::new(c.x - 4.0, c.y + 7.0),
            Pos2::new(c.x + 7.0, c.y),
        ];
        painter.add(egui::Shape::convex_polygon(
            pts,
            Color32::WHITE,
            Stroke::NONE,
        ));
    }
    response
}

/// Switch estilo pílula (ex.: AUTO).
pub fn toggle_pill(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let size = Vec2::new(36.0, 20.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let painter = ui.painter();
    let bg = if *on {
        Color32::from_rgb(59, 130, 246)
    } else {
        Color32::from_rgb(203, 213, 225)
    };
    painter.rect_filled(rect, CornerRadius::same(10), bg);
    let knob_x = if *on {
        rect.right() - 10.0
    } else {
        rect.left() + 10.0
    };
    painter.circle_filled(Pos2::new(knob_x, rect.center().y), 7.5, Color32::WHITE);
    response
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
