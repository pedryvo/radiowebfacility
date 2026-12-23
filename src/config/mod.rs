use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StreamProtocol {
    Icecast2,
    ShoutcastV1,
    ShoutcastV2,
}

impl StreamProtocol {
    pub fn label(self) -> &'static str {
        match self {
            Self::Icecast2 => "Icecast2",
            Self::ShoutcastV1 => "Shoutcast v1 (ICY)",
            Self::ShoutcastV2 => "Shoutcast v2 (Ultravox)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerProfile {
    pub name: String,
    pub protocol: StreamProtocol,
    pub host: String,
    pub port: u16,
    pub mount: String,
    pub stream_id: u16,
    pub username: String,
    pub password: String,
    pub admin_user: String,
    pub admin_password: String,
    pub use_tls: bool,
    pub station_name: String,
    pub genre: String,
    pub url: String,
    pub public: bool,
    pub vpn_keepalive_secs: u64,
}

impl Default for ServerProfile {
    fn default() -> Self {
        Self {
            name: "Icecast2 (VPN / Ao Vivo)".to_string(),
            protocol: StreamProtocol::Icecast2,
            host: "127.0.0.1".to_string(),
            port: 8000,
            mount: "/live".to_string(),
            stream_id: 1,
            username: "source".to_string(),
            password: String::new(),
            admin_user: "admin".to_string(),
            admin_password: String::new(),
            use_tls: false,
            station_name: "Web Rádio Studio".to_string(),
            genre: "Variado".to_string(),
            url: "https://localhost".to_string(),
            public: false,
            vpn_keepalive_secs: 10,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MusicSourceMode {
    #[default]
    Player,
    DesktopMix,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub mic_device: Option<String>,
    pub monitor_device: Option<String>,
    pub desktop_monitor_device: Option<String>,
    #[serde(default)]
    pub source_mode: MusicSourceMode,
    pub monitor_mic: bool,
    pub bitrate_kbps: u32,
    pub sample_rate: u32,
    pub mic_gain: f32,
    pub music_gain: f32,
    pub mic_muted: bool,
    pub music_muted: bool,
    pub auto_ducking: bool,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            mic_device: None,
            monitor_device: None,
            desktop_monitor_device: None,
            source_mode: MusicSourceMode::Player,
            monitor_mic: false,
            bitrate_kbps: 192,
            sample_rate: 44100,
            mic_gain: 0.85,
            music_gain: 0.92,
            mic_muted: false,
            music_muted: false,
            auto_ducking: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub active_profile_idx: usize,
    pub profiles: Vec<ServerProfile>,
    pub audio: AudioConfig,
    pub library_path: PathBuf,
}

impl Default for AppConfig {
    fn default() -> Self {
        let home = directories::UserDirs::new()
            .map(|u| {
                if let Some(audio) = u.audio_dir()
                    && audio.exists()
                {
                    return audio.to_path_buf();
                }
                let h = u.home_dir();
                let music = h.join("Music");
                if music.exists() {
                    return music;
                }
                let musica = h.join("Música");
                if musica.exists() {
                    return musica;
                }
                h.to_path_buf()
            })
            .unwrap_or_else(|| PathBuf::from("."));

        Self {
            active_profile_idx: 0,
            profiles: vec![
                ServerProfile::default(),
                ServerProfile {
                    name: "Shoutcast v1 Exemplo".to_string(),
                    protocol: StreamProtocol::ShoutcastV1,
                    host: "127.0.0.1".to_string(),
                    port: 8000,
                    mount: "/".to_string(),
                    stream_id: 1,
                    username: String::new(),
                    password: String::new(),
                    admin_user: "admin".to_string(),
                    admin_password: String::new(),
                    use_tls: false,
                    station_name: "Web Rádio Studio".to_string(),
                    genre: "Variado".to_string(),
                    url: "https://localhost".to_string(),
                    public: false,
                    vpn_keepalive_secs: 10,
                },
            ],
            audio: AudioConfig::default(),
            library_path: home,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> Result<PathBuf> {
        let dirs = ProjectDirs::from("com", "radiowebfacility", "radiowebfacility")
            .context("Não foi possível determinar o diretório de configuração")?;
        Ok(dirs.config_dir().join("config.toml"))
    }

    pub fn load() -> Self {
        let Ok(path) = Self::config_path() else {
            return Self::default();
        };
        if !path.exists() {
            let cfg = Self::default();
            let _ = cfg.save();
            return cfg;
        }
        match fs::read_to_string(&path) {
            Ok(content) => toml::from_str(&content).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }

    pub fn active_profile(&self) -> &ServerProfile {
        self.profiles
            .get(self.active_profile_idx)
            .unwrap_or(&self.profiles[0])
    }

    pub fn active_profile_mut(&mut self) -> &mut ServerProfile {
        if self.active_profile_idx >= self.profiles.len() {
            self.active_profile_idx = 0;
        }
        &mut self.profiles[self.active_profile_idx]
    }
}
