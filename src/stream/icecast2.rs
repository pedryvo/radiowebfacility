use anyhow::{Context, Result, bail};
use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::config::ServerProfile;
use crate::stream::{StreamTarget, connect_tcp_with_keepalive};

pub struct Icecast2Client {
    profile: ServerProfile,
    bitrate_kbps: u32,
    sample_rate: u32,
    stream: Option<TcpStream>,
    http: reqwest::Client,
}

impl Icecast2Client {
    pub fn new(profile: ServerProfile, bitrate_kbps: u32, sample_rate: u32) -> Self {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .unwrap_or_default();

        Self {
            profile,
            bitrate_kbps,
            sample_rate,
            stream: None,
            http,
        }
    }

    fn normalized_mount(&self) -> String {
        if self.profile.mount.starts_with('/') {
            self.profile.mount.clone()
        } else {
            format!("/{}", self.profile.mount)
        }
    }

    fn basic_auth(&self) -> String {
        let creds = format!("{}:{}", self.profile.username, self.profile.password);
        STANDARD.encode(creds.as_bytes())
    }

    fn base_http_url(&self) -> String {
        let scheme = if self.profile.use_tls {
            "https"
        } else {
            "http"
        };
        format!("{scheme}://{}:{}", self.profile.host, self.profile.port)
    }

    async fn try_put_handshake(&mut self) -> Result<TcpStream> {
        let mut stream = connect_tcp_with_keepalive(
            &self.profile.host,
            self.profile.port,
            self.profile.vpn_keepalive_secs,
        )
        .await?;

        let mount = self.normalized_mount();
        let auth = self.basic_auth();
        let public = if self.profile.public { "1" } else { "0" };
        let req = format!(
            "PUT {mount} HTTP/1.1\r\n\
             Host: {}:{}\r\n\
             Authorization: Basic {auth}\r\n\
             User-Agent: WebRadioStudio/0.1\r\n\
             Content-Type: audio/mpeg\r\n\
             Ice-Public: {public}\r\n\
             Ice-Name: {}\r\n\
             Ice-Genre: {}\r\n\
             Ice-Url: {}\r\n\
             Ice-Bitrate: {}\r\n\
             Ice-Audio-Info: samplerate={};channels=2;bitrate={}\r\n\
             Expect: 100-continue\r\n\r\n",
            self.profile.host,
            self.profile.port,
            self.profile.station_name,
            self.profile.genre,
            self.profile.url,
            self.bitrate_kbps,
            self.sample_rate,
            self.bitrate_kbps,
        );

        stream.write_all(req.as_bytes()).await?;
        let mut buf = [0u8; 1024];
        let n = tokio::time::timeout(std::time::Duration::from_secs(5), stream.read(&mut buf))
            .await
            .context("Timeout aguardando resposta do Icecast2")??;
        let resp = String::from_utf8_lossy(&buf[..n]);
        if resp.contains("100 Continue") || resp.contains("200 OK") {
            return Ok(stream);
        }
        bail!(
            "Icecast2 PUT recusado: {}",
            resp.lines().next().unwrap_or("")
        );
    }

    async fn try_source_handshake(&mut self) -> Result<TcpStream> {
        let mut stream = connect_tcp_with_keepalive(
            &self.profile.host,
            self.profile.port,
            self.profile.vpn_keepalive_secs,
        )
        .await?;

        let mount = self.normalized_mount();
        let auth = self.basic_auth();
        let public = if self.profile.public { "1" } else { "0" };
        let req = format!(
            "SOURCE {mount} ICE/1.0\r\n\
             Authorization: Basic {auth}\r\n\
             Content-Type: audio/mpeg\r\n\
             ice-public: {public}\r\n\
             ice-name: {}\r\n\
             ice-genre: {}\r\n\
             ice-url: {}\r\n\
             ice-bitrate: {}\r\n\
             ice-audio-info: samplerate={};channels=2;bitrate={}\r\n\r\n",
            self.profile.station_name,
            self.profile.genre,
            self.profile.url,
            self.bitrate_kbps,
            self.sample_rate,
            self.bitrate_kbps,
        );

        stream.write_all(req.as_bytes()).await?;
        let mut buf = [0u8; 1024];
        let n = tokio::time::timeout(std::time::Duration::from_secs(5), stream.read(&mut buf))
            .await
            .context("Timeout aguardando resposta SOURCE do Icecast2")??;
        let resp = String::from_utf8_lossy(&buf[..n]);
        if resp.contains("200 OK") {
            return Ok(stream);
        }
        bail!(
            "Icecast2 SOURCE recusado: {}",
            resp.lines().next().unwrap_or("")
        );
    }
}

#[async_trait]
impl StreamTarget for Icecast2Client {
    async fn connect(&mut self) -> Result<()> {
        match self.try_put_handshake().await {
            Ok(stream) => {
                self.stream = Some(stream);
                Ok(())
            }
            Err(_) => {
                let stream = self.try_source_handshake().await?;
                self.stream = Some(stream);
                Ok(())
            }
        }
    }

    async fn send_audio(&mut self, chunk: &[u8]) -> Result<()> {
        let stream = self.stream.as_mut().context("Icecast2 não conectado")?;
        stream.write_all(chunk).await?;
        Ok(())
    }

    async fn update_metadata(&self, song: &str) -> Result<()> {
        let mount = self.normalized_mount();
        let url = format!(
            "{}/admin/metadata?mount={}&mode=updinfo&song={}",
            self.base_http_url(),
            urlencoding::encode(&mount),
            urlencoding::encode(song)
        );
        self.http
            .get(url)
            .basic_auth(&self.profile.username, Some(&self.profile.password))
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }

    async fn fetch_listeners(&self) -> Result<Option<u32>> {
        #[derive(Deserialize)]
        struct IceStatsResponse {
            icestats: IceStats,
        }
        #[derive(Deserialize)]
        struct IceStats {
            source: Option<serde_json::Value>,
        }
        #[derive(Deserialize)]
        struct IceSource {
            listenurl: Option<String>,
            listeners: Option<u32>,
        }

        let url = format!("{}/status-json.xsl", self.base_http_url());
        let resp: IceStatsResponse = self.http.get(url).send().await?.json().await?;
        let mount = self.normalized_mount();

        let Some(source_val) = resp.icestats.source else {
            return Ok(None);
        };

        let sources: Vec<IceSource> = if source_val.is_array() {
            serde_json::from_value(source_val).unwrap_or_default()
        } else {
            serde_json::from_value::<IceSource>(source_val)
                .map(|s| vec![s])
                .unwrap_or_default()
        };

        let matched = sources
            .into_iter()
            .find(|s| {
                s.listenurl
                    .as_deref()
                    .map(|u| u.ends_with(&mount))
                    .unwrap_or(false)
            })
            .and_then(|s| s.listeners);

        Ok(matched)
    }

    async fn disconnect(&mut self) -> Result<()> {
        if let Some(mut stream) = self.stream.take() {
            let _ = stream.flush().await;
            let _ = stream.shutdown().await;
        }
        Ok(())
    }
}
