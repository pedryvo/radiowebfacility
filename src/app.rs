use chrono::Local;
use eframe::egui::{self, Color32, CornerRadius, Key, RichText, Stroke};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

use crate::audio::encoder::{gain_from_slider, linear_to_db};
use crate::audio::{
    AudioEngine, AudioTelemetry, list_input_devices, list_monitor_sources, list_output_devices,
};
use crate::config::{AppConfig, MusicSourceMode, ServerProfile, StreamProtocol};
use crate::library::{
    PlaylistQueue, TrackMetadata, format_mm_ss, fuzzy_search, list_audio_subfolders, scan_library,
};
use crate::stream::{ConnectionState, StreamCommand, StreamTelemetry};
use crate::ui::{
    ACCENT_BLUE, BG_CANVAS, TEXT_MUTED, VectorIcon, card_frame, configure_studio_style, draw_dot,
    draw_square_app_icon, horizontal_led_vu, icon_button, inline_icon, mini_waveform,
    play_pause_circle_button, sub_card_frame, toggle_pill, vertical_fader, vertical_led_vu,
};

pub struct WebRadioApp {
    config: AppConfig,
    audio: AudioEngine,
    stream_cmd_tx: mpsc::Sender<StreamCommand>,
    stream_telemetry: Arc<Mutex<StreamTelemetry>>,

    library: Vec<TrackMetadata>,
    current_folder: PathBuf,
    search_query: String,
    focus_search: bool,

    playlist: PlaylistQueue,
    last_finished_seq: u64,

    show_settings: bool,
    style_applied: bool,
    available_mics: Vec<String>,
    available_outputs: Vec<String>,
    available_monitors: Vec<String>,
}

impl WebRadioApp {
    pub fn new(
        config: AppConfig,
        audio: AudioEngine,
        stream_cmd_tx: mpsc::Sender<StreamCommand>,
        stream_telemetry: Arc<Mutex<StreamTelemetry>>,
    ) -> Self {
        let library = scan_library(&config.library_path);
        let current_folder = config.library_path.clone();
        let available_mics = list_input_devices();
        let available_outputs = list_output_devices();
        let available_monitors = list_monitor_sources();

        Self {
            config,
            audio,
            stream_cmd_tx,
            stream_telemetry,
            library,
            current_folder,
            search_query: String::new(),
            focus_search: false,
            playlist: PlaylistQueue::default(),
            last_finished_seq: 0,
            show_settings: false,
            style_applied: false,
            available_mics,
            available_outputs,
            available_monitors,
        }
    }

    fn play_current_track(&self) {
        if let Some(track) = self.playlist.current_track() {
            self.audio.play_file(track.path.clone());
            let _ = self
                .stream_cmd_tx
                .try_send(StreamCommand::UpdateMetadata(track.display_title()));
        }
    }

    fn toggle_live(&self, is_live: bool) {
        if is_live {
            let _ = self.stream_cmd_tx.try_send(StreamCommand::StopLive);
        } else {
            let profile = self.config.active_profile().clone();
            let _ = self.stream_cmd_tx.try_send(StreamCommand::GoLive {
                profile: Box::new(profile),
                bitrate_kbps: self.config.audio.bitrate_kbps,
                sample_rate: self.config.audio.sample_rate,
            });
        }
    }

    fn rescan_library(&mut self) {
        self.library = scan_library(&self.config.library_path);
        self.current_folder = self.config.library_path.clone();
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::P)) {
            self.focus_search = true;
        }
        if !ctx.wants_keyboard_input() {
            if ctx.input(|i| i.key_pressed(Key::Space)) {
                if self.audio.telemetry.is_playing.load(Ordering::Relaxed) {
                    self.audio.toggle_pause();
                } else {
                    self.play_current_track();
                }
            }
            if ctx.input(|i| i.key_pressed(Key::M)) {
                let prev = self.audio.controls.mic_muted.load(Ordering::Relaxed);
                self.audio
                    .controls
                    .mic_muted
                    .store(!prev, Ordering::Relaxed);
            }
        }
    }
}

impl eframe::App for WebRadioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Mantém 30+ FPS suaves para os VU meters e cronômetro
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
        self.handle_shortcuts(ctx);

        // Avanço automático (Modo Automático / AUTO)
        let seq = self
            .audio
            .telemetry
            .track_finished_seq
            .load(Ordering::Relaxed);
        if seq != self.last_finished_seq {
            self.last_finished_seq = seq;
            if self.playlist.auto_mode && self.playlist.advance().is_some() {
                self.play_current_track();
            }
        }

        let telemetry_snapshot = self.stream_telemetry.lock().unwrap().clone();

        if !self.style_applied {
            configure_studio_style(ctx);
            self.style_applied = true;
        }

        // TOP BAR
        egui::TopBottomPanel::top("top_bar")
            .exact_height(46.0)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(248, 250, 253))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(218, 224, 232)))
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    draw_square_app_icon(ui, 26.0);
                    ui.label(
                        RichText::new(format!("WEB RÁDIO STUDIO • v{}", env!("CARGO_PKG_VERSION")))
                            .strong()
                            .size(16.0)
                            .color(Color32::from_rgb(30, 41, 59)),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Config").on_hover_text("Configurações").clicked() {
                            self.show_settings = !self.show_settings;
                        }
                        inline_icon(ui, VectorIcon::Gear, 15.0, Color32::from_rgb(71, 85, 105));

                        ui.label(
                            RichText::new(format!(
                                "{:.1} kHz / {} kbps",
                                self.config.audio.sample_rate as f32 / 1000.0,
                                self.config.audio.bitrate_kbps
                            ))
                            .color(Color32::from_rgb(100, 116, 139)),
                        );

                        ui.separator();
                        let now = Local::now().format("%H:%M:%S").to_string();
                        ui.label(
                            RichText::new(now)
                                .monospace()
                                .strong()
                                .color(Color32::from_rgb(51, 65, 85)),
                        );

                        ui.separator();
                        let (dot_col, bg_col, txt_col) = match &telemetry_snapshot.state {
                            ConnectionState::Streaming => (
                                Color32::from_rgb(34, 197, 94),
                                Color32::from_rgb(236, 253, 245),
                                Color32::from_rgb(22, 101, 52),
                            ),
                            ConnectionState::Connecting | ConnectionState::Reconnecting(_) => (
                                Color32::from_rgb(234, 179, 8),
                                Color32::from_rgb(254, 249, 195),
                                Color32::from_rgb(133, 77, 14),
                            ),
                            ConnectionState::Error(_) => (
                                Color32::from_rgb(239, 68, 68),
                                Color32::from_rgb(254, 226, 226),
                                Color32::from_rgb(153, 27, 27),
                            ),
                            ConnectionState::Disconnected => (
                                Color32::from_rgb(148, 163, 184),
                                Color32::from_rgb(241, 245, 249),
                                Color32::from_rgb(71, 85, 105),
                            ),
                        };

                        egui::Frame::new()
                            .fill(bg_col)
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(203, 213, 225)))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(10, 4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    draw_dot(ui, dot_col, 4.0);
                                    ui.label(
                                        RichText::new(telemetry_snapshot.state.label())
                                            .size(11.5)
                                            .strong()
                                            .color(txt_col),
                                    );
                                });
                            });

                        let prof = self.config.active_profile();
                        let prof_tag = if prof.protocol == StreamProtocol::Icecast2 {
                            format!("{} • {}", prof.protocol.label(), prof.mount)
                        } else {
                            format!("{} • :{}", prof.protocol.label(), prof.port)
                        };
                        ui.label(
                            RichText::new(prof_tag)
                                .size(11.5)
                                .color(Color32::from_rgb(71, 85, 105)),
                        );
                    });
                });
            });

        // PAINEL ESQUERDO (Transmissão ao vivo + Mixer de Áudio)
        egui::SidePanel::left("left_panel")
            .exact_width(285.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(BG_CANVAS)
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(ctx, |ui| {
                // Card: Transmissão ao vivo
                let is_live = telemetry_snapshot.state.is_live();
                let is_busy = matches!(
                    telemetry_snapshot.state,
                    ConnectionState::Connecting | ConnectionState::Reconnecting(_)
                );
                let mut live_frame = card_frame(ui);
                if is_live {
                    live_frame =
                        live_frame.stroke(Stroke::new(1.8_f32, Color32::from_rgb(220, 38, 38)));
                }
                live_frame.show(ui, |ui| {
                    ui.label(RichText::new("Transmissão ao vivo").strong().size(13.5));
                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        let badge_bg = if is_live {
                            Color32::from_rgb(220, 38, 38)
                        } else {
                            Color32::from_rgb(148, 163, 184)
                        };
                        egui::Frame::new()
                            .fill(badge_bg)
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(10, 6))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    draw_dot(ui, Color32::WHITE, 4.5);
                                    ui.label(
                                        RichText::new("LIVE")
                                            .strong()
                                            .size(16.0)
                                            .color(Color32::WHITE),
                                    );
                                });
                            });

                        let elapsed_secs = telemetry_snapshot
                            .live_since
                            .map(|t| t.elapsed().as_secs())
                            .unwrap_or(0);
                        let h = elapsed_secs / 3600;
                        let m = (elapsed_secs % 3600) / 60;
                        let s = elapsed_secs % 60;
                        ui.label(
                            RichText::new(format!("{h:02}:{m:02}:{s:02}"))
                                .monospace()
                                .strong()
                                .size(22.0),
                        );
                    });

                    ui.add_space(8.0);
                    let btn_label = if is_live || is_busy {
                        "ENCERRAR AO VIVO"
                    } else {
                        "ENTRAR AO VIVO"
                    };
                    let btn_fill = if is_live || is_busy {
                        Color32::from_rgb(220, 38, 38)
                    } else {
                        Color32::from_rgb(22, 163, 74)
                    };
                    let btn = egui::Button::new(
                        RichText::new(btn_label)
                            .strong()
                            .size(13.0)
                            .color(Color32::WHITE),
                    )
                    .fill(btn_fill)
                    .stroke(Stroke::NONE)
                    .min_size(egui::vec2(ui.available_width(), 38.0));

                    if ui.add(btn).clicked() {
                        self.toggle_live(is_live || is_busy);
                    }

                    ui.add_space(6.0);
                    let prof = self.config.active_profile();
                    ui.label(
                        RichText::new(format!(
                            "Alvo: {} ({}:{} {})",
                            prof.name, prof.host, prof.port, prof.mount
                        ))
                        .size(11.5)
                        .color(Color32::from_rgb(71, 85, 105)),
                    );

                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let status_txt = if is_live { "NO AR" } else { "OFFLINE" };
                        ui.label(
                            RichText::new(format!("STATUS: {status_txt}"))
                                .size(11.5)
                                .strong()
                                .color(if is_live {
                                    Color32::from_rgb(185, 28, 28)
                                } else {
                                    Color32::from_rgb(71, 85, 105)
                                }),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let listeners = telemetry_snapshot
                                .listeners
                                .map(|n| n.to_string())
                                .unwrap_or_else(|| "—".to_string());
                            ui.label(
                                RichText::new(format!("OUVINTES: {listeners}"))
                                    .size(11.5)
                                    .strong()
                                    .color(Color32::from_rgb(71, 85, 105)),
                            );
                        });
                    });
                });

                ui.add_space(10.0);

                // Card: MIXER DE ÁUDIO
                card_frame(ui).show(ui, |ui| {
                    ui.label(RichText::new("MIXER DE ÁUDIO").strong().size(13.5));
                    ui.separator();
                    ui.add_space(4.0);

                    // Seletor de fonte do canal 2: Player Principal ou Saída Geral do PC
                    let mut source_mode = self.audio.controls.source_mode();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Fonte:").size(11.5).strong());
                        if ui
                            .selectable_label(source_mode == MusicSourceMode::Player, "Player")
                            .clicked()
                        {
                            source_mode = MusicSourceMode::Player;
                            self.audio.controls.set_source_mode(source_mode);
                            self.config.audio.source_mode = source_mode;
                        }
                        if ui
                            .selectable_label(
                                source_mode == MusicSourceMode::DesktopMix,
                                "Saída do PC",
                            )
                            .on_hover_text(
                                "Captura o áudio geral do computador (PipeWire/PulseAudio)",
                            )
                            .clicked()
                        {
                            source_mode = MusicSourceMode::DesktopMix;
                            self.audio.controls.set_source_mode(source_mode);
                            self.config.audio.source_mode = source_mode;
                        }
                    });
                    ui.add_space(4.0);

                    let mic_peak = AudioTelemetry::get_peak(&self.audio.telemetry.mic_peak);
                    let mus_peak = AudioTelemetry::get_peak(&self.audio.telemetry.music_peak);
                    let master_peak = AudioTelemetry::get_peak(&self.audio.telemetry.master_peak_l)
                        .max(AudioTelemetry::get_peak(
                            &self.audio.telemetry.master_peak_r,
                        ));

                    ui.columns(2, |cols| {
                        // Canal VOZ
                        sub_card_frame().show(&mut cols[0], |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("VOZ").strong());
                                let mut gain = self.audio.controls.mic_gain();
                                let db = linear_to_db(gain_from_slider(gain));
                                ui.label(
                                    RichText::new(format!("{db:.1} dB  {:.0}%", gain * 100.0))
                                        .small(),
                                );
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.add_space(10.0);
                                    vertical_led_vu(ui, mic_peak, 160.0);
                                    ui.add_space(6.0);
                                    if vertical_fader(ui, &mut gain, 160.0).changed() {
                                        self.audio.controls.set_mic_gain(gain);
                                        self.config.audio.mic_gain = gain;
                                    }
                                });
                                ui.add_space(6.0);
                                let mut muted =
                                    self.audio.controls.mic_muted.load(Ordering::Relaxed);
                                let mic_label = if muted {
                                    "MIC MUTADO (M)"
                                } else {
                                    "MIC ABERTO (M)"
                                };
                                let mute_btn = egui::Button::new(
                                    RichText::new(mic_label)
                                        .size(10.5)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(if muted {
                                    Color32::from_rgb(220, 38, 38)
                                } else {
                                    Color32::from_rgb(22, 163, 74)
                                });
                                if ui.add(mute_btn).clicked() {
                                    muted = !muted;
                                    self.audio
                                        .controls
                                        .mic_muted
                                        .store(muted, Ordering::Relaxed);
                                    self.config.audio.mic_muted = muted;
                                }
                                ui.label(RichText::new("Microfone 01").small().weak());
                            });
                        });

                        // Canal MÚSICA / SAÍDA DO PC
                        let is_desktop = source_mode == MusicSourceMode::DesktopMix;
                        sub_card_frame().show(&mut cols[1], |ui| {
                            ui.vertical_centered(|ui| {
                                ui.horizontal(|ui| {
                                    let ch_title = if is_desktop { "SAÍDA PC" } else { "MÚSICA" };
                                    ui.label(RichText::new(ch_title).strong());
                                    if self.audio.telemetry.ducking_active.load(Ordering::Relaxed) {
                                        egui::Frame::new()
                                            .fill(Color32::from_rgb(245, 158, 11))
                                            .corner_radius(CornerRadius::same(4))
                                            .inner_margin(egui::Margin::symmetric(5, 1))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    RichText::new("DUCK")
                                                        .size(9.5)
                                                        .strong()
                                                        .color(Color32::WHITE),
                                                );
                                            });
                                    }
                                });
                                let mut gain = self.audio.controls.music_gain();
                                let db = linear_to_db(gain_from_slider(gain));
                                ui.label(
                                    RichText::new(format!("{db:.1} dB  {:.0}%", gain * 100.0))
                                        .small(),
                                );
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.add_space(10.0);
                                    vertical_led_vu(ui, mus_peak, 160.0);
                                    ui.add_space(6.0);
                                    if vertical_fader(ui, &mut gain, 160.0).changed() {
                                        self.audio.controls.set_music_gain(gain);
                                        self.config.audio.music_gain = gain;
                                    }
                                });
                                ui.add_space(6.0);
                                let mut muted =
                                    self.audio.controls.music_muted.load(Ordering::Relaxed);
                                let mute_btn = egui::Button::new(
                                    RichText::new("MUTE").small().strong().color(if muted {
                                        Color32::WHITE
                                    } else {
                                        Color32::BLACK
                                    }),
                                )
                                .fill(if muted {
                                    Color32::from_rgb(220, 38, 38)
                                } else {
                                    Color32::from_rgb(241, 245, 249)
                                });
                                if ui.add(mute_btn).clicked() {
                                    muted = !muted;
                                    self.audio
                                        .controls
                                        .music_muted
                                        .store(muted, Ordering::Relaxed);
                                    self.config.audio.music_muted = muted;
                                }
                                let sub_lbl = if is_desktop {
                                    "Mix Geral do PC"
                                } else {
                                    "Player Principal"
                                };
                                ui.label(RichText::new(sub_lbl).small().weak());
                            });
                        });
                    });

                    ui.add_space(8.0);
                    ui.separator();
                    ui.horizontal(|ui| {
                        let m_db = linear_to_db(master_peak);
                        ui.label(
                            RichText::new(format!("MASTER: {m_db:.1} dB"))
                                .small()
                                .strong(),
                        );
                        let w = ui.available_width().max(60.0);
                        horizontal_led_vu(ui, master_peak, w);
                    });
                    ui.add_space(4.0);
                    let mut duck = self.audio.controls.auto_ducking.load(Ordering::Relaxed);
                    ui.horizontal(|ui| {
                        toggle_pill(ui, &mut duck);
                        if duck != self.audio.controls.auto_ducking.load(Ordering::Relaxed) {
                            self.audio
                                .controls
                                .auto_ducking
                                .store(duck, Ordering::Relaxed);
                            self.config.audio.auto_ducking = duck;
                        }
                        ui.label(
                            RichText::new("Auto-Duck (abaixar música ao falar)")
                                .size(11.5)
                                .color(Color32::from_rgb(71, 85, 105)),
                        );
                    });

                    ui.add_space(4.0);
                    let mut mon_mic = self.audio.controls.monitor_mic.load(Ordering::Relaxed);
                    ui.horizontal(|ui| {
                        toggle_pill(ui, &mut mon_mic);
                        if mon_mic != self.audio.controls.monitor_mic.load(Ordering::Relaxed) {
                            self.audio
                                .controls
                                .monitor_mic
                                .store(mon_mic, Ordering::Relaxed);
                            self.config.audio.monitor_mic = mon_mic;
                        }
                        ui.label(
                            RichText::new("Ouvir meu mic no fone (Monitor)")
                                .size(11.5)
                                .color(Color32::from_rgb(71, 85, 105)),
                        );
                    });
                });
            });

        // PAINEL CENTRAL DIREITO (Navegador de Arquivos + Player & Playlist)
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG_CANVAS)
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(ctx, |ui| {
                // Card Superior: NAVEGADOR DE ARQUIVOS / FUZZY FINDER
                let browser_scroll_h = (ui.available_height() * 0.28).clamp(130.0, 220.0);
                card_frame(ui).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("NAVEGADOR DE ARQUIVOS / FUZZY FINDER")
                                .strong()
                                .size(13.5),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_button(
                                ui,
                                VectorIcon::Refresh,
                                24.0,
                                false,
                                "Atualizar biblioteca",
                            )
                            .clicked()
                            {
                                self.rescan_library();
                            }
                        });
                    });
                    ui.add_space(6.0);

                    egui::Frame::new()
                        .fill(Color32::from_rgb(248, 250, 252))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(203, 213, 225)))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                inline_icon(ui, VectorIcon::Search, 16.0, TEXT_MUTED);
                                let search_resp = ui.add(
                                    egui::TextEdit::singleline(&mut self.search_query)
                                        .frame(false)
                                        .desired_width(ui.available_width())
                                        .hint_text("Buscar música, artista ou pasta... (Ctrl + P)"),
                                );
                                if self.focus_search {
                                    search_resp.request_focus();
                                    self.focus_search = false;
                                }
                            });
                        });

                    ui.add_space(4.0);
                    // Breadcrumb clicável + botão Voltar + Carregar pasta inteira
                    let mut next_folder: Option<PathBuf> = None;
                    let mut load_whole_folder = false;
                    ui.horizontal_wrapped(|ui| {
                        if self.current_folder != self.config.library_path
                            && icon_button(
                                ui,
                                VectorIcon::Back,
                                22.0,
                                false,
                                "Voltar uma pasta",
                            )
                            .clicked()
                            && let Some(parent) = self.current_folder.parent()
                        {
                            next_folder = Some(parent.to_path_buf());
                        }
                        if ui.small_button("Biblioteca").clicked() {
                            next_folder = Some(self.config.library_path.clone());
                        }
                        if let Ok(rel) = self.current_folder.strip_prefix(&self.config.library_path)
                        {
                            let mut acc = self.config.library_path.clone();
                            for comp in rel.components() {
                                acc.push(comp.as_os_str());
                                ui.label(RichText::new(">").weak().small());
                                let label = comp.as_os_str().to_string_lossy().to_string();
                                if ui.small_button(&label).clicked() {
                                    next_folder = Some(acc.clone());
                                }
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .small_button("+ Carregar pasta na fila")
                                .on_hover_text("Adiciona todas as faixas desta pasta na fila")
                                .clicked()
                            {
                                load_whole_folder = true;
                            }
                        });
                    });
                    if load_whole_folder {
                        let was_empty = self.playlist.items.is_empty();
                        let tracks: Vec<TrackMetadata> = self
                            .library
                            .iter()
                            .filter(|t| t.path.starts_with(&self.current_folder))
                            .cloned()
                            .collect();
                        for t in tracks {
                            self.playlist.enqueue(t);
                        }
                        if was_empty && !self.audio.telemetry.is_playing.load(Ordering::Relaxed) {
                            self.play_current_track();
                        }
                    }
                    if let Some(f) = next_folder {
                        self.current_folder = f;
                    }
                    ui.separator();

                    let mut to_enqueue: Option<TrackMetadata> = None;
                    let mut enter_folder: Option<PathBuf> = None;

                    egui::ScrollArea::vertical()
                        .id_salt("browser_scroll")
                        .max_height(browser_scroll_h)
                        .show(ui, |ui| {
                            if self.search_query.trim().is_empty() {
                                // Navegação por pasta atual: apenas subpastas que possuem áudio + arquivos da pasta
                                let subfolders =
                                    list_audio_subfolders(&self.current_folder, &self.library);
                                for (dir, count) in &subfolders {
                                    let name = dir
                                        .file_name()
                                        .and_then(|n| n.to_str())
                                        .unwrap_or("Pasta");
                                    ui.horizontal(|ui| {
                                        inline_icon(ui, VectorIcon::Folder, 15.0, TEXT_MUTED);
                                        if ui
                                            .selectable_label(false, format!("{name} ({count})"))
                                            .clicked()
                                        {
                                            enter_folder = Some(dir.clone());
                                        }
                                    });
                                }

                                let folder_tracks: Vec<&TrackMetadata> = self
                                    .library
                                    .iter()
                                    .filter(|t| {
                                        t.path.parent() == Some(self.current_folder.as_path())
                                    })
                                    .collect();

                                if folder_tracks.is_empty() && subfolders.is_empty() {
                                    ui.label(
                                        RichText::new(
                                            "Nenhuma faixa nesta pasta. Ajuste a pasta da biblioteca em Config.",
                                        )
                                        .size(12.0)
                                        .color(Color32::from_rgb(100, 116, 139)),
                                    );
                                }

                                for track in folder_tracks {
                                    ui.horizontal(|ui| {
                                        inline_icon(ui, VectorIcon::AudioNote, 15.0, ACCENT_BLUE);
                                        if ui
                                            .selectable_label(false, &track.file_name)
                                            .double_clicked()
                                        {
                                            to_enqueue = Some(track.clone());
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if icon_button(
                                                    ui,
                                                    VectorIcon::Plus,
                                                    20.0,
                                                    false,
                                                    "Adicionar à fila",
                                                )
                                                .clicked()
                                                {
                                                    to_enqueue = Some(track.clone());
                                                }
                                                ui.label(
                                                    RichText::new(track.formatted_duration())
                                                        .monospace()
                                                        .small()
                                                        .weak(),
                                                );
                                            },
                                        );
                                    });
                                }
                            } else {
                                let results = fuzzy_search(&self.library, &self.search_query);
                                if results.is_empty() {
                                    ui.label(
                                        RichText::new("Nenhuma faixa encontrada para a busca.")
                                            .weak(),
                                    );
                                }
                                for track in results.into_iter().take(150) {
                                    ui.horizontal(|ui| {
                                        inline_icon(ui, VectorIcon::AudioNote, 15.0, ACCENT_BLUE);
                                        if ui
                                            .selectable_label(false, &track.file_name)
                                            .double_clicked()
                                        {
                                            to_enqueue = Some(track.clone());
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if icon_button(
                                                    ui,
                                                    VectorIcon::Plus,
                                                    20.0,
                                                    false,
                                                    "Adicionar à fila",
                                                )
                                                .clicked()
                                                {
                                                    to_enqueue = Some(track.clone());
                                                }
                                                ui.label(
                                                    RichText::new(track.formatted_duration())
                                                        .monospace()
                                                        .small()
                                                        .weak(),
                                                );
                                            },
                                        );
                                    });
                                }
                            }
                        });

                    if let Some(dir) = enter_folder {
                        self.current_folder = dir;
                    }

                    if let Some(track) = to_enqueue {
                        let was_empty = self.playlist.items.is_empty();
                        self.playlist.enqueue(track);
                        if was_empty && !self.audio.telemetry.is_playing.load(Ordering::Relaxed) {
                            self.play_current_track();
                        }
                    }
                });

                ui.add_space(10.0);

                // Card Inferior: PLAYER & PLAYLIST
                card_frame(ui).show(ui, |ui| {
                    ui.label(RichText::new("PLAYER & PLAYLIST").strong().size(13.5));
                    ui.separator();

                    let is_playing = self.audio.telemetry.is_playing.load(Ordering::Relaxed);
                    let is_paused = self.audio.telemetry.is_paused.load(Ordering::Relaxed);
                    let elapsed_s = self.audio.telemetry.elapsed_ms.load(Ordering::Relaxed) / 1000;
                    let duration_s = self.audio.telemetry.duration_ms.load(Ordering::Relaxed) / 1000;

                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            let (title, sub) = if let Some(cur) = self.playlist.current_track() {
                                (
                                    cur.display_title(),
                                    format!(
                                        "Álbum: {} • {} / {}",
                                        if cur.album.is_empty() {
                                            "—"
                                        } else {
                                            &cur.album
                                        },
                                        format_mm_ss(elapsed_s),
                                        format_mm_ss(duration_s.max(cur.duration_secs))
                                    ),
                                )
                            } else {
                                ("Nenhuma faixa selecionada".to_string(), "00:00 / 00:00".to_string())
                            };
                            ui.label(RichText::new(title).strong().size(15.0));
                            ui.label(RichText::new(sub).small().weak());
                            let total_dur = self
                                .playlist
                                .current_track()
                                .map(|c| duration_s.max(c.duration_secs))
                                .unwrap_or(duration_s);
                            let progress = if total_dur > 0 {
                                (elapsed_s as f32 / total_dur as f32).clamp(0.0, 1.0)
                            } else {
                                0.0
                            };
                            if let Some(seek_frac) = mini_waveform(ui, progress, 280.0, total_dur) {
                                self.audio.seek_fraction(seek_frac);
                            }
                        });

                        ui.add_space(16.0);
                        // Controles de transporte vetoriais
                        if icon_button(ui, VectorIcon::Prev, 28.0, false, "Faixa anterior")
                            .clicked()
                            && self.playlist.previous().is_some()
                        {
                            self.play_current_track();
                        }
                        if play_pause_circle_button(ui, is_playing && !is_paused).clicked() {
                            if is_playing {
                                self.audio.toggle_pause();
                            } else {
                                self.play_current_track();
                            }
                        }
                        if icon_button(ui, VectorIcon::Stop, 28.0, false, "Parar").clicked() {
                            self.audio.stop_playback();
                        }
                        if icon_button(ui, VectorIcon::Next, 28.0, false, "Próxima faixa")
                            .clicked()
                            && self.playlist.advance().is_some()
                        {
                            self.play_current_track();
                        }
                        if icon_button(
                            ui,
                            VectorIcon::Shuffle,
                            28.0,
                            self.playlist.shuffle,
                            "Ordem aleatória",
                        )
                        .clicked()
                        {
                            self.playlist.shuffle = !self.playlist.shuffle;
                        }
                        if icon_button(
                            ui,
                            VectorIcon::Repeat,
                            28.0,
                            self.playlist.repeat,
                            "Repetir fila",
                        )
                        .clicked()
                        {
                            self.playlist.repeat = !self.playlist.repeat;
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    toggle_pill(ui, &mut self.playlist.auto_mode);
                                    ui.label(RichText::new("AUTO").strong());
                                });
                                let label = if self.playlist.auto_mode {
                                    "Modo Automático: Ativado"
                                } else {
                                    "Modo Automático: Manual"
                                };
                                ui.label(RichText::new(label).small().weak());
                            });
                        });
                    });

                    ui.add_space(8.0);
                    ui.label(RichText::new("FILA DE REPRODUÇÃO").small().strong());
                    ui.separator();

                    let mut action: Option<QueueAction> = None;
                    let next_idx = self.playlist.current_index.and_then(|cur| {
                        if cur + 1 < self.playlist.items.len() {
                            Some(cur + 1)
                        } else if self.playlist.repeat && !self.playlist.items.is_empty() {
                            Some(0)
                        } else {
                            None
                        }
                    });
                    egui::ScrollArea::vertical()
                        .id_salt("queue_scroll")
                        .max_height(ui.available_height() - 28.0)
                        .show(ui, |ui| {
                            if self.playlist.items.is_empty() {
                                ui.add_space(12.0);
                                ui.label(
                                    RichText::new(
                                        "Fila vazia — adicione faixas com + acima ou clique em \"+ Carregar pasta na fila\".",
                                    )
                                    .size(12.0)
                                    .color(Color32::from_rgb(100, 116, 139)),
                                );
                            }
                            for (idx, item) in self.playlist.items.iter().enumerate() {
                                let is_cur = self.playlist.current_index == Some(idx);
                                let is_next = !is_cur && next_idx == Some(idx);
                                ui.horizontal(|ui| {
                                    let prefix = if is_cur { ">" } else { " " };
                                    let tag = if is_cur && is_playing {
                                        " [NO AR]"
                                    } else if is_next {
                                        " [A SEGUIR]"
                                    } else {
                                        ""
                                    };
                                    let text = format!(
                                        "{prefix} {:02}. {} — {}{tag}",
                                        idx + 1,
                                        item.display_title(),
                                        item.formatted_duration(),
                                    );
                                    let mut rt = RichText::new(text);
                                    if is_cur {
                                        rt = rt.strong();
                                    }
                                    if ui.selectable_label(is_cur, rt).double_clicked() {
                                        action = Some(QueueAction::PlayIdx(idx));
                                    }

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if icon_button(
                                                ui,
                                                VectorIcon::Close,
                                                20.0,
                                                false,
                                                "Remover da fila",
                                            )
                                            .clicked()
                                            {
                                                action = Some(QueueAction::Remove(idx));
                                            }
                                            if icon_button(
                                                ui,
                                                VectorIcon::Down,
                                                20.0,
                                                false,
                                                "Mover para baixo",
                                            )
                                            .clicked()
                                            {
                                                action = Some(QueueAction::Down(idx));
                                            }
                                            if icon_button(
                                                ui,
                                                VectorIcon::Up,
                                                20.0,
                                                false,
                                                "Mover para cima",
                                            )
                                            .clicked()
                                            {
                                                action = Some(QueueAction::Up(idx));
                                            }
                                        },
                                    );
                                });
                            }
                        });

                    if let Some(act) = action {
                        match act {
                            QueueAction::PlayIdx(i) => {
                                self.playlist.current_index = Some(i);
                                self.play_current_track();
                            }
                            QueueAction::Remove(i) => self.playlist.remove(i),
                            QueueAction::Up(i) => self.playlist.move_up(i),
                            QueueAction::Down(i) => self.playlist.move_down(i),
                        }
                    }

                    ui.separator();
                    let next_name = self
                        .playlist
                        .next_track_preview()
                        .map(|t| t.display_title())
                        .unwrap_or_else(|| "—".to_string());
                    ui.label(
                        RichText::new(format!(
                            "Total: {} faixas • {} • Próxima: {}",
                            self.playlist.items.len(),
                            format_mm_ss(self.playlist.total_duration_secs()),
                            next_name
                        ))
                        .small()
                        .weak(),
                    );
                });
            });

        // MODAL DE CONFIGURAÇÕES (Servidores Icecast2/Shoutcast + VPN + Áudio)
        if self.show_settings {
            let mut open = self.show_settings;
            egui::Window::new("Configurações — Servidor & Áudio")
                .open(&mut open)
                .resizable(true)
                .default_width(480.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Perfil ativo:");
                        egui::ComboBox::from_id_salt("profile_select")
                            .selected_text(self.config.active_profile().name.clone())
                            .show_ui(ui, |ui| {
                                for (i, p) in self.config.profiles.iter().enumerate() {
                                    ui.selectable_value(
                                        &mut self.config.active_profile_idx,
                                        i,
                                        &p.name,
                                    );
                                }
                            });
                        if ui.button("+ Novo Perfil").clicked() {
                            self.config.profiles.push(ServerProfile::default());
                            self.config.active_profile_idx = self.config.profiles.len() - 1;
                        }
                    });

                    ui.separator();
                    let profile = self.config.active_profile_mut();
                    egui::Grid::new("server_grid")
                        .num_columns(2)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("Nome do Perfil:");
                            ui.text_edit_singleline(&mut profile.name);
                            ui.end_row();

                            ui.label("Protocolo:");
                            egui::ComboBox::from_id_salt("proto_select")
                                .selected_text(profile.protocol.label())
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut profile.protocol,
                                        StreamProtocol::Icecast2,
                                        StreamProtocol::Icecast2.label(),
                                    );
                                    ui.selectable_value(
                                        &mut profile.protocol,
                                        StreamProtocol::ShoutcastV1,
                                        StreamProtocol::ShoutcastV1.label(),
                                    );
                                    ui.selectable_value(
                                        &mut profile.protocol,
                                        StreamProtocol::ShoutcastV2,
                                        StreamProtocol::ShoutcastV2.label(),
                                    );
                                });
                            ui.end_row();

                            ui.label("Host / IP (VPN):");
                            ui.text_edit_singleline(&mut profile.host);
                            ui.end_row();

                            ui.label("Porta:");
                            ui.add(egui::DragValue::new(&mut profile.port));
                            ui.end_row();

                            if profile.protocol == StreamProtocol::Icecast2 {
                                ui.label("Mountpoint:");
                                ui.text_edit_singleline(&mut profile.mount);
                                ui.end_row();
                            } else if profile.protocol == StreamProtocol::ShoutcastV2 {
                                ui.label("Stream ID (sid):");
                                ui.add(egui::DragValue::new(&mut profile.stream_id));
                                ui.end_row();
                            }

                            ui.label("Usuário Source:");
                            ui.text_edit_singleline(&mut profile.username);
                            ui.end_row();

                            ui.label("Senha Source:");
                            ui.add(
                                egui::TextEdit::singleline(&mut profile.password).password(true),
                            );
                            ui.end_row();

                            ui.label("Nome da Rádio:");
                            ui.text_edit_singleline(&mut profile.station_name);
                            ui.end_row();

                            ui.label("Gênero:");
                            ui.text_edit_singleline(&mut profile.genre);
                            ui.end_row();
                        });

                    ui.separator();
                    ui.label(RichText::new("Áudio & Biblioteca").strong());
                    let mut lib_str = self.config.library_path.to_string_lossy().to_string();
                    ui.horizontal(|ui| {
                        ui.label("Pasta de Músicas:");
                        if ui.text_edit_singleline(&mut lib_str).changed() {
                            self.config.library_path = PathBuf::from(&lib_str);
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label("Microfone:");
                        let current_mic = self
                            .config
                            .audio
                            .mic_device
                            .clone()
                            .unwrap_or_else(|| "Padrão do sistema".to_string());
                        egui::ComboBox::from_id_salt("mic_select")
                            .selected_text(current_mic)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.config.audio.mic_device,
                                    None,
                                    "Padrão do sistema",
                                );
                                for dev in &self.available_mics {
                                    ui.selectable_value(
                                        &mut self.config.audio.mic_device,
                                        Some(dev.clone()),
                                        dev,
                                    );
                                }
                            });
                    });

                    ui.horizontal(|ui| {
                        ui.label("Saída Monitor:");
                        let current_out = self
                            .config
                            .audio
                            .monitor_device
                            .clone()
                            .unwrap_or_else(|| "Padrão do sistema".to_string());
                        egui::ComboBox::from_id_salt("out_select")
                            .selected_text(current_out)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.config.audio.monitor_device,
                                    None,
                                    "Padrão do sistema",
                                );
                                for dev in &self.available_outputs {
                                    ui.selectable_value(
                                        &mut self.config.audio.monitor_device,
                                        Some(dev.clone()),
                                        dev,
                                    );
                                }
                            });
                    });

                    ui.horizontal(|ui| {
                        ui.label("Fonte Saída do PC:");
                        let current_mon = self
                            .config
                            .audio
                            .desktop_monitor_device
                            .clone()
                            .unwrap_or_else(|| "Saída padrão (@DEFAULT_MONITOR@)".to_string());
                        egui::ComboBox::from_id_salt("desk_mon_select")
                            .selected_text(current_mon)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.config.audio.desktop_monitor_device,
                                    None,
                                    "Saída padrão (@DEFAULT_MONITOR@)",
                                );
                                for dev in &self.available_monitors {
                                    ui.selectable_value(
                                        &mut self.config.audio.desktop_monitor_device,
                                        Some(dev.clone()),
                                        dev,
                                    );
                                }
                            });
                        *self.audio.controls.desktop_monitor_device.lock().unwrap() =
                            self.config.audio.desktop_monitor_device.clone();
                    });

                    ui.horizontal(|ui| {
                        ui.label("Bitrate MP3:");
                        egui::ComboBox::from_id_salt("br_select")
                            .selected_text(format!("{} kbps", self.config.audio.bitrate_kbps))
                            .show_ui(ui, |ui| {
                                for br in [96u32, 128, 160, 192, 256, 320] {
                                    ui.selectable_value(
                                        &mut self.config.audio.bitrate_kbps,
                                        br,
                                        format!("{br} kbps"),
                                    );
                                }
                            });
                    });

                    ui.add_space(8.0);
                    if ui.button("💾 Salvar e Recarregar Biblioteca").clicked() {
                        let _ = self.config.save();
                        self.rescan_library();
                        self.show_settings = false;
                    }
                });
            if !open {
                self.show_settings = false;
            }
        }
    }
}

enum QueueAction {
    PlayIdx(usize),
    Remove(usize),
    Up(usize),
    Down(usize),
}
