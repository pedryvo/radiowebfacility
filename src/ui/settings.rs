use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::audio::{
    AudioEngine, AudioTelemetry, MonitorSourceInfo, list_input_devices, list_monitor_sources,
    list_output_devices, resolve_default_monitor,
};
use crate::config::{AppConfig, MusicSourceMode, ServerProfile, StreamProtocol};
use crate::ui::{ACCENT_BLUE, horizontal_led_vu, sub_card_frame, toggle_pill};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    Server,
    Audio,
    Library,
}

pub struct SettingsState {
    pub active_tab: SettingsTab,
    pub conn_test_result: Arc<Mutex<Option<(bool, String)>>>,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            active_tab: SettingsTab::Audio,
            conn_test_result: Arc::new(Mutex::new(None)),
        }
    }
}

pub struct SettingsContext<'a> {
    pub config: &'a mut AppConfig,
    pub audio: &'a AudioEngine,
    pub available_mics: &'a mut Vec<String>,
    pub available_outputs: &'a mut Vec<String>,
    pub available_monitors: &'a mut Vec<MonitorSourceInfo>,
    pub library_count: usize,
}

pub enum SettingsAction {
    None,
    SaveAndClose,
    RescanLibrary,
}

pub fn render_settings_window(
    ctx: &egui::Context,
    open: &mut bool,
    state: &mut SettingsState,
    sctx: SettingsContext<'_>,
) -> SettingsAction {
    let mut action = SettingsAction::None;
    let mut window_open = *open;

    egui::Window::new("Configurações — Estúdio, Rede & Áudio")
        .open(&mut window_open)
        .resizable(true)
        .default_width(640.0)
        .default_height(540.0)
        .show(ctx, |ui| {
            // Barra de abas
            ui.horizontal(|ui| {
                ui.selectable_value(&mut state.active_tab, SettingsTab::Server, "Servidor & VPN");
                ui.selectable_value(
                    &mut state.active_tab,
                    SettingsTab::Audio,
                    "Áudio, Loopback & Diagnóstico",
                );
                ui.selectable_value(
                    &mut state.active_tab,
                    SettingsTab::Library,
                    "Biblioteca & Atalhos",
                );
            });
            ui.separator();

            egui::ScrollArea::vertical()
                .max_height(ui.available_height() - 44.0)
                .show(ui, |ui| match state.active_tab {
                    SettingsTab::Server => render_server_tab(ui, state, sctx.config),
                    SettingsTab::Audio => render_audio_tab(
                        ui,
                        sctx.config,
                        sctx.audio,
                        sctx.available_mics,
                        sctx.available_outputs,
                        sctx.available_monitors,
                    ),
                    SettingsTab::Library => {
                        if render_library_tab(ui, sctx.config, sctx.library_count) {
                            action = SettingsAction::RescanLibrary;
                        }
                    }
                });

            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Salvar e Aplicar")
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(ACCENT_BLUE),
                    )
                    .clicked()
                {
                    action = SettingsAction::SaveAndClose;
                }
                if ui.button("Fechar").clicked() {
                    *open = false;
                }
            });
        });

    if !window_open {
        *open = false;
    }
    action
}

fn render_server_tab(ui: &mut egui::Ui, state: &mut SettingsState, config: &mut AppConfig) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Perfil ativo:").strong());
        egui::ComboBox::from_id_salt("profile_select")
            .selected_text(config.active_profile().name.clone())
            .show_ui(ui, |ui| {
                for (i, p) in config.profiles.iter().enumerate() {
                    ui.selectable_value(&mut config.active_profile_idx, i, &p.name);
                }
            });
        if ui.button("+ Novo").clicked() {
            config.profiles.push(ServerProfile::default());
            config.active_profile_idx = config.profiles.len() - 1;
        }
        if ui.button("Duplicar").clicked() {
            let mut copy = config.active_profile().clone();
            copy.name = format!("{} (Cópia)", copy.name);
            config.profiles.push(copy);
            config.active_profile_idx = config.profiles.len() - 1;
        }
        if config.profiles.len() > 1 && ui.button("Remover").clicked() {
            config.profiles.remove(config.active_profile_idx);
            config.active_profile_idx = config.active_profile_idx.saturating_sub(1);
        }
    });

    ui.add_space(8.0);
    let profile = config.active_profile_mut();

    sub_card_frame().show(ui, |ui| {
        ui.label(RichText::new("Conexão & Protocolo").strong());
        ui.add_space(4.0);
        egui::Grid::new("server_conn_grid")
            .num_columns(2)
            .spacing([14.0, 6.0])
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

                ui.label("Keepalive VPN (seg):");
                ui.add(egui::DragValue::new(&mut profile.vpn_keepalive_secs).range(5..=60));
                ui.end_row();

                ui.label("TLS / HTTPS:");
                ui.checkbox(
                    &mut profile.use_tls,
                    "Usar conexão segura (quando suportado)",
                );
                ui.end_row();
            });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Testar Conexão TCP").clicked() {
                let host = profile.host.clone();
                let port = if profile.protocol == StreamProtocol::ShoutcastV1 {
                    profile.port.saturating_add(1)
                } else {
                    profile.port
                };
                let res_arc = state.conn_test_result.clone();
                *res_arc.lock().unwrap() = Some((true, format!("Testando {host}:{port}...")));
                std::thread::spawn(move || {
                    let t0 = Instant::now();
                    let addr_res = (host.as_str(), port).to_socket_addrs();
                    let outcome = match addr_res.and_then(|mut it| {
                        it.next()
                            .ok_or_else(|| std::io::Error::other("Endereço não resolvido"))
                    }) {
                        Ok(addr) => match TcpStream::connect_timeout(&addr, Duration::from_secs(4))
                        {
                            Ok(_) => (
                                true,
                                format!("Conexão TCP OK ({} ms)", t0.elapsed().as_millis()),
                            ),
                            Err(e) => (false, format!("Falha TCP: {e}")),
                        },
                        Err(e) => (false, format!("Erro DNS/Host: {e}")),
                    };
                    *res_arc.lock().unwrap() = Some(outcome);
                });
            }

            if let Some((ok, msg)) = state.conn_test_result.lock().unwrap().as_ref() {
                let col = if *ok {
                    Color32::from_rgb(22, 163, 74)
                } else {
                    Color32::from_rgb(220, 38, 38)
                };
                ui.label(RichText::new(msg).color(col).strong());
            }
        });
    });

    ui.add_space(8.0);
    sub_card_frame().show(ui, |ui| {
        ui.label(RichText::new("Credenciais & Metadados da Estação").strong());
        ui.add_space(4.0);
        egui::Grid::new("server_auth_grid")
            .num_columns(2)
            .spacing([14.0, 6.0])
            .show(ui, |ui| {
                ui.label("Usuário Source:");
                ui.text_edit_singleline(&mut profile.username);
                ui.end_row();

                ui.label("Senha Source:");
                ui.add(egui::TextEdit::singleline(&mut profile.password).password(true));
                ui.end_row();

                ui.label("Nome da Rádio:");
                ui.text_edit_singleline(&mut profile.station_name);
                ui.end_row();

                ui.label("Gênero:");
                ui.text_edit_singleline(&mut profile.genre);
                ui.end_row();

                ui.label("URL da Rádio:");
                ui.text_edit_singleline(&mut profile.url);
                ui.end_row();

                ui.label("Diretório Público:");
                ui.checkbox(
                    &mut profile.public,
                    "Listar estação nos diretórios públicos",
                );
                ui.end_row();
            });
    });
}

fn render_audio_tab(
    ui: &mut egui::Ui,
    config: &mut AppConfig,
    audio: &AudioEngine,
    available_mics: &mut Vec<String>,
    available_outputs: &mut Vec<String>,
    available_monitors: &mut Vec<MonitorSourceInfo>,
) {
    // 1. MICROFONE (VOZ)
    sub_card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("1. Microfone (Canal VOZ)").strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Atualizar dispositivos").clicked() {
                    *available_mics = list_input_devices();
                    *available_outputs = list_output_devices();
                    *available_monitors = list_monitor_sources();
                }
            });
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Entrada:");
            let current_mic = config
                .audio
                .mic_device
                .clone()
                .unwrap_or_else(|| "Padrão do sistema".to_string());
            egui::ComboBox::from_id_salt("mic_select_tab")
                .selected_text(current_mic)
                .width(340.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut config.audio.mic_device, None, "Padrão do sistema");
                    for dev in available_mics.iter() {
                        ui.selectable_value(&mut config.audio.mic_device, Some(dev.clone()), dev);
                    }
                });
        });
        let mic_status = audio.telemetry.mic_status.lock().unwrap().clone();
        ui.label(
            RichText::new(format!("Status: {mic_status}"))
                .size(11.5)
                .color(Color32::from_rgb(71, 85, 105)),
        );
        let mic_peak = AudioTelemetry::get_peak(&audio.telemetry.mic_peak);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Nível:").size(11.5));
            horizontal_led_vu(ui, mic_peak, 260.0);
        });
    });

    ui.add_space(8.0);

    // 2. SAÍDA DO PC / LOOPBACK
    sub_card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("2. Saída do PC / Loopback (Canal SAÍDA PC)").strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut is_desktop = audio.controls.source_mode() == MusicSourceMode::DesktopMix;
                if toggle_pill(ui, &mut is_desktop).changed() {
                    let mode = if is_desktop {
                        MusicSourceMode::DesktopMix
                    } else {
                        MusicSourceMode::Player
                    };
                    audio.controls.set_source_mode(mode);
                    config.audio.source_mode = mode;
                }
                ui.label(RichText::new("Testar/Ativar Saída do PC:").size(11.5));
            });
        });
        ui.label(
            RichText::new(
                "Captura qualquer som do computador (Chrome, Spotify, YouTube, DAW) via PipeWire/PulseAudio (.monitor). Não é enviado às caixas locais para evitar microfonia.",
            )
            .size(11.5)
            .color(Color32::from_rgb(100, 116, 139)),
        );
        ui.add_space(4.0);

        let default_mon = resolve_default_monitor();
        let current_mon_label = match &config.audio.desktop_monitor_device {
            None => format!("Automático (Padrão: {default_mon})"),
            Some(name) => available_monitors
                .iter()
                .find(|m| &m.name == name)
                .map(|m| format!("{} ({})", m.description, m.name))
                .unwrap_or_else(|| name.clone()),
        };

        ui.horizontal(|ui| {
            ui.label("Monitor:");
            egui::ComboBox::from_id_salt("desk_mon_select_tab")
                .selected_text(current_mon_label)
                .width(420.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut config.audio.desktop_monitor_device,
                        None,
                        format!("Automático (Padrão: {default_mon})"),
                    );
                    for mon in available_monitors.iter() {
                        ui.selectable_value(
                            &mut config.audio.desktop_monitor_device,
                            Some(mon.name.clone()),
                            format!("{} ({})", mon.description, mon.name),
                        );
                    }
                });
            *audio.controls.desktop_monitor_device.lock().unwrap() =
                config.audio.desktop_monitor_device.clone();
        });

        let desk_status = audio.telemetry.desktop_status.lock().unwrap().clone();
        let status_color = if desk_status.starts_with("Ativo") {
            Color32::from_rgb(22, 163, 74)
        } else if desk_status.contains("Erro") || desk_status.contains("não encontrado") {
            Color32::from_rgb(220, 38, 38)
        } else {
            Color32::from_rgb(71, 85, 105)
        };
        egui::Frame::new()
            .fill(Color32::from_rgb(241, 245, 249))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(203, 213, 225)))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!("Diagnóstico: {desk_status}"))
                        .size(11.5)
                        .color(status_color)
                        .strong(),
                );
                let desk_peak = AudioTelemetry::get_peak(&audio.telemetry.desktop_peak);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Sinal Loopback:").size(11.5));
                    horizontal_led_vu(ui, desk_peak, 260.0);
                });
            });
    });

    ui.add_space(8.0);

    // 3. MONITORAMENTO LOCAL & ENCODER MP3
    sub_card_frame().show(ui, |ui| {
        ui.label(RichText::new("3. Saída Local & Encoder MP3").strong());
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Saída Monitor (Fones):");
            let current_out = config
                .audio
                .monitor_device
                .clone()
                .unwrap_or_else(|| "Padrão do sistema".to_string());
            egui::ComboBox::from_id_salt("out_select_tab")
                .selected_text(current_out)
                .width(300.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut config.audio.monitor_device,
                        None,
                        "Padrão do sistema",
                    );
                    for dev in available_outputs.iter() {
                        ui.selectable_value(
                            &mut config.audio.monitor_device,
                            Some(dev.clone()),
                            dev,
                        );
                    }
                });
        });
        let out_status = audio.telemetry.output_status.lock().unwrap().clone();
        ui.label(
            RichText::new(format!("Status: {out_status}"))
                .size(11.5)
                .color(Color32::from_rgb(71, 85, 105)),
        );

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Bitrate MP3:");
            egui::ComboBox::from_id_salt("br_select_tab")
                .selected_text(format!(
                    "{} kbps (44.1 kHz Stereo)",
                    config.audio.bitrate_kbps
                ))
                .show_ui(ui, |ui| {
                    for br in [96u32, 128, 160, 192, 256, 320] {
                        ui.selectable_value(
                            &mut config.audio.bitrate_kbps,
                            br,
                            format!("{br} kbps"),
                        );
                    }
                });
        });
    });
}

fn render_library_tab(ui: &mut egui::Ui, config: &mut AppConfig, library_count: usize) -> bool {
    let mut rescan = false;
    sub_card_frame().show(ui, |ui| {
        ui.label(RichText::new("Pasta da Biblioteca Musical").strong());
        ui.add_space(4.0);
        let mut lib_str = config.library_path.to_string_lossy().to_string();
        ui.horizontal(|ui| {
            ui.label("Diretório raiz:");
            if ui
                .add(egui::TextEdit::singleline(&mut lib_str).desired_width(360.0))
                .changed()
            {
                config.library_path = PathBuf::from(&lib_str);
            }
            if ui.button("Reindexar agora").clicked() {
                rescan = true;
            }
        });
        ui.label(
            RichText::new(format!("Faixas indexadas atualmente: {library_count}"))
                .size(11.5)
                .color(Color32::from_rgb(71, 85, 105)),
        );
    });

    ui.add_space(8.0);
    sub_card_frame().show(ui, |ui| {
        ui.label(RichText::new("Atalhos de Teclado").strong());
        ui.add_space(4.0);
        egui::Grid::new("shortcuts_grid")
            .num_columns(2)
            .spacing([18.0, 4.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Ctrl + P").monospace().strong());
                ui.label("Focar na busca fuzzy de músicas");
                ui.end_row();
                ui.label(RichText::new("Espaço").monospace().strong());
                ui.label("Play / Pause no Player Principal");
                ui.end_row();
                ui.label(RichText::new("M").monospace().strong());
                ui.label("Abrir / Mutar microfone (VOZ)");
                ui.end_row();
            });
    });
    rescan
}
