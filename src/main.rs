mod app;
mod audio;
mod config;
mod library;
mod stream;
mod ui;

use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tracing_subscriber::EnvFilter;

use crate::app::WebRadioApp;
use crate::audio::AudioEngine;
use crate::config::AppConfig;
use crate::stream::{StreamCommand, StreamTelemetry, run_stream_manager};

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,radiowebfacility=debug")),
        )
        .init();

    let config = AppConfig::load();
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Falha ao iniciar runtime Tokio");

    let (cmd_tx, cmd_rx) = mpsc::channel::<StreamCommand>(32);
    let (audio_tx, audio_rx) = mpsc::channel::<Vec<u8>>(128);
    let stream_telemetry = Arc::new(Mutex::new(StreamTelemetry::default()));

    let tel_clone = stream_telemetry.clone();
    rt.spawn(async move {
        run_stream_manager(cmd_rx, audio_rx, tel_clone).await;
    });

    let audio_engine = AudioEngine::start(&config.audio, audio_tx);

    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 680.0])
            .with_min_inner_size([920.0, 560.0])
            .with_icon(Arc::new(crate::ui::app_icon_data())),
        ..Default::default()
    };

    let title = format!("Web Rádio Studio • v{}", env!("CARGO_PKG_VERSION"));
    eframe::run_native(
        &title,
        native_options,
        Box::new(move |_cc| {
            Ok(Box::new(WebRadioApp::new(
                config,
                audio_engine,
                cmd_tx,
                stream_telemetry,
            )))
        }),
    )
}
