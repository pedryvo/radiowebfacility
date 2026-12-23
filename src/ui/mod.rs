use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Shadow, Stroke, Vec2};

pub mod settings;

pub const BG_CANVAS: Color32 = Color32::from_rgb(236, 240, 245);
pub const BG_CARD: Color32 = Color32::from_rgb(255, 255, 255);
pub const BG_SUBCARD: Color32 = Color32::from_rgb(248, 250, 252);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(218, 224, 232);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(30, 41, 59);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(100, 116, 139);
pub const ACCENT_BLUE: Color32 = Color32::from_rgb(37, 99, 235);

#[derive(Clone, Copy)]
pub enum VectorIcon {
    Search,
    Folder,
    AudioNote,
    Gear,
    Refresh,
    Prev,
    Stop,
    Next,
    Shuffle,
    Repeat,
    Up,
    Down,
    Close,
    Plus,
    Back,
}

pub fn configure_studio_style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = BG_CANVAS;
    visuals.window_fill = BG_CARD;
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.window_shadow = Shadow {
        offset: [0, 4],
        blur: 14,
        spread: 0,
        color: Color32::from_black_alpha(22),
    };
    visuals.widgets.noninteractive.bg_fill = BG_SUBCARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);

    visuals.widgets.inactive.bg_fill = Color32::from_rgb(241, 245, 249);
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(241, 245, 249);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(203, 213, 225));
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(226, 232, 240);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(226, 232, 240);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(148, 163, 184));
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = Color32::from_rgb(219, 234, 254);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT_BLUE);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    visuals.selection.bg_fill = Color32::from_rgb(219, 234, 254);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT_BLUE);

    let mut style = (*ctx.style()).clone();
    style.visuals = visuals;
    style.spacing.button_padding = Vec2::new(10.0, 5.0);
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    ctx.set_style(style);
}

pub fn card_frame(_ui: &egui::Ui) -> egui::Frame {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .shadow(Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: Color32::from_black_alpha(14),
        })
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

/// Ícone quadrado chamativo do Web Rádio Studio (canto superior esquerdo).
pub fn draw_square_app_icon(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let painter = ui.painter();

    // Fundo totalmente quadrado com gradiente visual em 2 faixas vibrantes
    painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(255, 42, 60));
    let lower = Rect::from_min_max(
        Pos2::new(rect.left(), rect.center().y),
        Pos2::new(rect.right(), rect.bottom()),
    );
    painter.rect_filled(lower, CornerRadius::ZERO, Color32::from_rgb(255, 115, 0));

    let c = rect.center();
    let r = size * 0.5;
    // Ondas ciano neon
    let wave_stroke = Stroke::new((size * 0.08).max(1.5), Color32::from_rgb(0, 245, 212));
    painter.line_segment(
        [
            Pos2::new(c.x - r * 0.58, c.y - r * 0.35),
            Pos2::new(c.x - r * 0.58, c.y + r * 0.25),
        ],
        wave_stroke,
    );
    painter.line_segment(
        [
            Pos2::new(c.x + r * 0.58, c.y - r * 0.35),
            Pos2::new(c.x + r * 0.58, c.y + r * 0.25),
        ],
        wave_stroke,
    );

    // Cápsula do microfone em branco
    let mic_rect = Rect::from_center_size(
        Pos2::new(c.x, c.y - r * 0.12),
        Vec2::new(size * 0.28, size * 0.44),
    );
    painter.rect_filled(
        mic_rect,
        CornerRadius::same((size * 0.14) as u8),
        Color32::WHITE,
    );

    // Base escura inferior
    let bar = Rect::from_min_max(
        Pos2::new(rect.left(), rect.bottom() - size * 0.20),
        rect.max,
    );
    painter.rect_filled(bar, CornerRadius::ZERO, Color32::from_rgb(15, 23, 42));
}

/// Gera `IconData` 64x64 RGBA totalmente quadrado para a janela do aplicativo.
pub fn app_icon_data() -> egui::IconData {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let t = (x + y) as f32 / (2.0 * size as f32);
            // Gradiente vibrante: #ff0055 -> #ff5e00 -> #ffb800
            let (mut r, mut g, mut b) = if t < 0.5 {
                let k = t * 2.0;
                (255.0, 94.0 * k, 85.0 * (1.0 - k))
            } else {
                let k = (t - 0.5) * 2.0;
                (255.0, 94.0 + 90.0 * k, 0.0)
            };

            let dx = x as f32 - 32.0;
            let dy = y as f32 - 26.0;
            // Microfone branco central
            let in_mic = dx.abs() <= 7.0 && dy.abs() <= 13.0;
            // Ondas ciano neon
            let dist = (dx * dx + dy * dy).sqrt();
            let in_wave = (15.0..=18.5).contains(&dist) && dx.abs() > 9.0;
            // Barra inferior escura
            let in_bar = y >= 50;

            if in_bar {
                r = 15.0;
                g = 23.0;
                b = 42.0;
            } else if in_mic {
                r = 255.0;
                g = 255.0;
                b = 255.0;
            } else if in_wave {
                r = 0.0;
                g = 245.0;
                b = 212.0;
            }

            let idx = (y * size + x) * 4;
            rgba[idx] = r as u8;
            rgba[idx + 1] = g as u8;
            rgba[idx + 2] = b as u8;
            rgba[idx + 3] = 255;
        }
    }
    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

/// Ícone vetorial inline sem texto.
pub fn inline_icon(ui: &mut egui::Ui, icon: VectorIcon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_icon(ui.painter(), rect.center(), size * 0.72, icon, color);
}

/// Botão compacto com ícone vetorial.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: VectorIcon,
    size: f32,
    active: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let bg = if active {
        Color32::from_rgb(219, 234, 254)
    } else if response.hovered() {
        Color32::from_rgb(226, 232, 240)
    } else {
        Color32::from_rgb(248, 250, 252)
    };
    let border = if active {
        ACCENT_BLUE
    } else {
        Color32::from_rgb(203, 213, 225)
    };
    let fg = if active { ACCENT_BLUE } else { TEXT_PRIMARY };

    ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, border),
        egui::StrokeKind::Inside,
    );
    paint_icon(ui.painter(), rect.center(), size * 0.48, icon, fg);
    response.on_hover_text(tooltip)
}

fn paint_icon(painter: &egui::Painter, c: Pos2, r: f32, icon: VectorIcon, color: Color32) {
    let stroke = Stroke::new(1.6_f32, color);
    match icon {
        VectorIcon::Search => {
            let center = Pos2::new(c.x - r * 0.15, c.y - r * 0.15);
            painter.circle_stroke(center, r * 0.45, stroke);
            painter.line_segment(
                [
                    Pos2::new(center.x + r * 0.32, center.y + r * 0.32),
                    Pos2::new(c.x + r * 0.65, c.y + r * 0.65),
                ],
                stroke,
            );
        }
        VectorIcon::Folder => {
            let box_rect =
                Rect::from_center_size(Pos2::new(c.x, c.y + r * 0.1), Vec2::new(r * 1.25, r * 0.9));
            painter.rect_stroke(
                box_rect,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment(
                [
                    Pos2::new(box_rect.left(), box_rect.top()),
                    Pos2::new(box_rect.left() + r * 0.5, box_rect.top() - r * 0.2),
                ],
                stroke,
            );
        }
        VectorIcon::AudioNote => {
            painter.circle_filled(Pos2::new(c.x - r * 0.2, c.y + r * 0.35), r * 0.22, color);
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y + r * 0.35),
                    Pos2::new(c.x, c.y - r * 0.45),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y - r * 0.45),
                    Pos2::new(c.x + r * 0.4, c.y - r * 0.25),
                ],
                stroke,
            );
        }
        VectorIcon::Gear => {
            painter.circle_stroke(c, r * 0.42, stroke);
            painter.circle_filled(c, r * 0.15, color);
        }
        VectorIcon::Refresh => {
            painter.circle_stroke(c, r * 0.48, stroke);
            let pts = vec![
                Pos2::new(c.x + r * 0.2, c.y - r * 0.6),
                Pos2::new(c.x + r * 0.6, c.y - r * 0.2),
                Pos2::new(c.x + r * 0.15, c.y - r * 0.15),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        VectorIcon::Prev => {
            painter.line_segment(
                [
                    Pos2::new(c.x - r * 0.45, c.y - r * 0.45),
                    Pos2::new(c.x - r * 0.45, c.y + r * 0.45),
                ],
                stroke,
            );
            let pts = vec![
                Pos2::new(c.x + r * 0.45, c.y - r * 0.45),
                Pos2::new(c.x + r * 0.45, c.y + r * 0.45),
                Pos2::new(c.x - r * 0.3, c.y),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        VectorIcon::Stop => {
            let rect = Rect::from_center_size(c, Vec2::splat(r * 0.85));
            painter.rect_filled(rect, CornerRadius::same(1), color);
        }
        VectorIcon::Next => {
            painter.line_segment(
                [
                    Pos2::new(c.x + r * 0.45, c.y - r * 0.45),
                    Pos2::new(c.x + r * 0.45, c.y + r * 0.45),
                ],
                stroke,
            );
            let pts = vec![
                Pos2::new(c.x - r * 0.45, c.y - r * 0.45),
                Pos2::new(c.x - r * 0.45, c.y + r * 0.45),
                Pos2::new(c.x + r * 0.3, c.y),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        VectorIcon::Shuffle => {
            painter.line_segment(
                [
                    Pos2::new(c.x - r * 0.55, c.y - r * 0.35),
                    Pos2::new(c.x + r * 0.55, c.y + r * 0.35),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x - r * 0.55, c.y + r * 0.35),
                    Pos2::new(c.x + r * 0.55, c.y - r * 0.35),
                ],
                stroke,
            );
        }
        VectorIcon::Repeat => {
            let rect = Rect::from_center_size(c, Vec2::new(r * 1.1, r * 0.7));
            painter.rect_stroke(
                rect,
                CornerRadius::same(3),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        VectorIcon::Up => {
            let pts = vec![
                Pos2::new(c.x, c.y - r * 0.35),
                Pos2::new(c.x - r * 0.45, c.y + r * 0.3),
                Pos2::new(c.x + r * 0.45, c.y + r * 0.3),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        VectorIcon::Down => {
            let pts = vec![
                Pos2::new(c.x - r * 0.45, c.y - r * 0.3),
                Pos2::new(c.x + r * 0.45, c.y - r * 0.3),
                Pos2::new(c.x, c.y + r * 0.35),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        VectorIcon::Close => {
            painter.line_segment(
                [
                    Pos2::new(c.x - r * 0.4, c.y - r * 0.4),
                    Pos2::new(c.x + r * 0.4, c.y + r * 0.4),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x + r * 0.4, c.y - r * 0.4),
                    Pos2::new(c.x - r * 0.4, c.y + r * 0.4),
                ],
                stroke,
            );
        }
        VectorIcon::Plus => {
            painter.line_segment(
                [
                    Pos2::new(c.x - r * 0.45, c.y),
                    Pos2::new(c.x + r * 0.45, c.y),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y - r * 0.45),
                    Pos2::new(c.x, c.y + r * 0.45),
                ],
                stroke,
            );
        }
        VectorIcon::Back => {
            painter.line_segment(
                [
                    Pos2::new(c.x - r * 0.45, c.y),
                    Pos2::new(c.x + r * 0.45, c.y),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x - r * 0.45, c.y),
                    Pos2::new(c.x - r * 0.05, c.y - r * 0.38),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x - r * 0.45, c.y),
                    Pos2::new(c.x - r * 0.05, c.y + r * 0.38),
                ],
                stroke,
            );
        }
    }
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

    let track_rect = Rect::from_center_size(rect.center(), Vec2::new(4.0, height - 16.0));
    painter.rect_filled(
        track_rect,
        CornerRadius::same(2),
        Color32::from_rgb(188, 196, 208),
    );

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
        ACCENT_BLUE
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

/// Desenha uma mini waveform interativa (clicável/arrastável para Seek).
pub fn mini_waveform(
    ui: &mut egui::Ui,
    progress: f32,
    width: f32,
    duration_secs: u64,
) -> Option<f32> {
    let height = 24.0;
    let bars = 48usize;
    let gap = 2.0;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, height), Sense::click_and_drag());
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
            ACCENT_BLUE
        } else {
            Color32::from_rgb(203, 213, 225)
        };
        painter.rect_filled(bar_rect, CornerRadius::same(1), color);
    }

    if let Some(hover_pos) = response.hover_pos()
        && duration_secs > 0
    {
        let frac = ((hover_pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        let hover_s = (duration_secs as f32 * frac) as u64;
        response
            .clone()
            .on_hover_text(format!("Ir para {:02}:{:02}", hover_s / 60, hover_s % 60));
    }

    if (response.clicked() || response.drag_stopped())
        && let Some(pos) = response.interact_pointer_pos()
    {
        let frac = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        return Some(frac);
    }
    None
}
