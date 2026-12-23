use anyhow::{Context, Result};
use async_trait::async_trait;
use socket2::{SockRef, TcpKeepalive};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tracing::{error, info, warn};

use crate::config::{ServerProfile, StreamProtocol};

pub mod icecast2;
pub mod shoutcast_v1;
pub mod shoutcast_v2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Streaming,
    Reconnecting(u32),
    Error(String),
}

impl ConnectionState {
    pub fn label(&self) -> String {
        match self {
            Self::Disconnected => "DESCONECTADO".to_string(),
            Self::Connecting => "CONECTANDO...".to_string(),
            Self::Streaming => "CONECTADO • STREAMING".to_string(),
            Self::Reconnecting(attempt) => format!("RECONECTANDO ({attempt})..."),
            Self::Error(msg) => format!("ERRO: {msg}"),
        }
    }

    pub fn is_live(&self) -> bool {
        matches!(self, Self::Streaming)
    }
}

#[derive(Debug, Clone)]
pub struct StreamTelemetry {
    pub state: ConnectionState,
    pub listeners: Option<u32>,
    pub live_since: Option<Instant>,
    pub bytes_sent: u64,
}

impl Default for StreamTelemetry {
    fn default() -> Self {
        Self {
            state: ConnectionState::Disconnected,
            listeners: None,
            live_since: None,
            bytes_sent: 0,
        }
    }
}

#[derive(Debug, Clone)]
pub enum StreamCommand {
    GoLive {
        profile: Box<ServerProfile>,
        bitrate_kbps: u32,
        sample_rate: u32,
    },
    StopLive,
    UpdateMetadata(String),
}

#[async_trait]
pub trait StreamTarget: Send + Sync {
    async fn connect(&mut self) -> Result<()>;
    async fn send_audio(&mut self, chunk: &[u8]) -> Result<()>;
    async fn update_metadata(&self, song: &str) -> Result<()>;
    async fn fetch_listeners(&self) -> Result<Option<u32>>;
    async fn disconnect(&mut self) -> Result<()>;
}

pub async fn connect_tcp_with_keepalive(
    host: &str,
    port: u16,
    keepalive_secs: u64,
) -> Result<TcpStream> {
    let addr = format!("{host}:{port}");
    let stream = tokio::time::timeout(Duration::from_secs(8), TcpStream::connect(&addr))
        .await
        .with_context(|| format!("Timeout conectando em {addr} (verifique a VPN)"))?
        .with_context(|| format!("Falha TCP ao conectar em {addr}"))?;

    stream.set_nodelay(true)?;
    let sock_ref = SockRef::from(&stream);
    let keepalive = TcpKeepalive::new()
        .with_time(Duration::from_secs(keepalive_secs.max(5)))
        .with_interval(Duration::from_secs(5));
    let _ = sock_ref.set_tcp_keepalive(&keepalive);
    Ok(stream)
}

pub fn build_target(
    profile: ServerProfile,
    bitrate_kbps: u32,
    sample_rate: u32,
) -> Box<dyn StreamTarget> {
    match profile.protocol {
        StreamProtocol::Icecast2 => Box::new(icecast2::Icecast2Client::new(
            profile,
            bitrate_kbps,
            sample_rate,
        )),
        StreamProtocol::ShoutcastV1 => {
            Box::new(shoutcast_v1::ShoutcastV1Client::new(profile, bitrate_kbps))
        }
        StreamProtocol::ShoutcastV2 => Box::new(shoutcast_v2::ShoutcastV2Client::new(
            profile,
            bitrate_kbps,
            sample_rate,
        )),
    }
}

pub async fn run_stream_manager(
    mut cmd_rx: mpsc::Receiver<StreamCommand>,
    mut audio_rx: mpsc::Receiver<Vec<u8>>,
    telemetry: Arc<Mutex<StreamTelemetry>>,
) {
    let mut active_profile: Option<(ServerProfile, u32, u32)> = None;
    let mut target: Option<Box<dyn StreamTarget>> = None;
    let mut current_song = String::new();
    let mut reconnect_attempt: u32 = 0;
    let mut stats_interval = tokio::time::interval(Duration::from_secs(5));

    loop {
        tokio::select! {
            Some(cmd) = cmd_rx.recv() => {
                match cmd {
                    StreamCommand::GoLive { profile, bitrate_kbps, sample_rate } => {
                        if let Some(mut old) = target.take() {
                            let _ = old.disconnect().await;
                        }
                        {
                            let mut t = telemetry.lock().unwrap();
                            t.state = ConnectionState::Connecting;
                            t.bytes_sent = 0;
                        }
                        reconnect_attempt = 0;
                        active_profile = Some((*profile.clone(), bitrate_kbps, sample_rate));

                        let mut client = build_target(*profile, bitrate_kbps, sample_rate);
                        match client.connect().await {
                            Ok(()) => {
                                info!("Conectado ao servidor de streaming");
                                if !current_song.is_empty() {
                                    let _ = client.update_metadata(&current_song).await;
                                }
                                let listeners = client.fetch_listeners().await.unwrap_or(None);
                                {
                                    let mut t = telemetry.lock().unwrap();
                                    t.state = ConnectionState::Streaming;
                                    t.live_since = Some(Instant::now());
                                    t.listeners = listeners;
                                }
                                target = Some(client);
                            }
                            Err(err) => {
                                error!("Falha ao conectar: {err:#}");
                                {
                                    let mut t = telemetry.lock().unwrap();
                                    t.state = ConnectionState::Error(err.to_string());
                                    t.live_since = None;
                                }
                                active_profile = None;
                            }
                        }
                    }
                    StreamCommand::StopLive => {
                        active_profile = None;
                        reconnect_attempt = 0;
                        if let Some(mut old) = target.take() {
                            let _ = old.disconnect().await;
                        }
                        let mut t = telemetry.lock().unwrap();
                        t.state = ConnectionState::Disconnected;
                        t.live_since = None;
                        t.listeners = None;
                    }
                    StreamCommand::UpdateMetadata(song) => {
                        current_song = song.clone();
                        if let Some(ref client) = target
                            && let Err(err) = client.update_metadata(&song).await
                        {
                            warn!("Falha ao atualizar metadados: {err:#}");
                        }
                    }
                }
            }

            Some(chunk) = audio_rx.recv() => {
                if let Some(ref mut client) = target {
                    if let Err(err) = client.send_audio(&chunk).await {
                        warn!("Erro ao enviar áudio (VPN/rede): {err:#}");
                        let _ = client.disconnect().await;
                        target = None;

                        if let Some((ref profile, br, sr)) = active_profile {
                            reconnect_attempt += 1;
                            {
                                let mut t = telemetry.lock().unwrap();
                                t.state = ConnectionState::Reconnecting(reconnect_attempt);
                            }
                            let backoff = (1u64 << reconnect_attempt.min(4)).min(16);
                            tokio::time::sleep(Duration::from_secs(backoff)).await;

                            let mut retry = build_target(profile.clone(), br, sr);
                            if retry.connect().await.is_ok() {
                                reconnect_attempt = 0;
                                if !current_song.is_empty() {
                                    let _ = retry.update_metadata(&current_song).await;
                                }
                                {
                                    let mut t = telemetry.lock().unwrap();
                                    t.state = ConnectionState::Streaming;
                                }
                                target = Some(retry);
                            }
                        }
                    } else {
                        let mut t = telemetry.lock().unwrap();
                        t.bytes_sent += chunk.len() as u64;
                    }
                }
            }

            _ = stats_interval.tick() => {
                if let Some(ref client) = target
                    && let Ok(listeners) = client.fetch_listeners().await
                {
                    let mut t = telemetry.lock().unwrap();
                    t.listeners = listeners;
                }
            }
        }
    }
}
