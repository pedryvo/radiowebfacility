use anyhow::{Context, Result, bail};
use async_trait::async_trait;
use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::config::ServerProfile;
use crate::stream::{StreamTarget, connect_tcp_with_keepalive};

/// Cliente Shoutcast v2 (DNAS) utilizando framing Ultravox 2.1.
pub struct ShoutcastV2Client {
    profile: ServerProfile,
    bitrate_kbps: u32,
    sample_rate: u32,
    stream: Option<TcpStream>,
    http: reqwest::Client,
}

impl ShoutcastV2Client {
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

    fn encode_uvox_packet(msg_type: u16, payload: &[u8]) -> Vec<u8> {
        let len = payload.len() as u16;
        let mut pkt = Vec::with_capacity(7 + payload.len());
        pkt.push(0x5A); // Sync byte Ultravox 2.1
        pkt.push(0x00); // QoS / Reserved
        pkt.extend_from_slice(&msg_type.to_be_bytes());
        pkt.extend_from_slice(&len.to_be_bytes());
        pkt.extend_from_slice(payload);
        pkt.push(0x00); // Trailing byte
        pkt
    }

    async fn send_uvox(&mut self, msg_type: u16, payload: &[u8]) -> Result<()> {
        let stream = self.stream.as_mut().context("Shoutcast v2 não conectado")?;
        let pkt = Self::encode_uvox_packet(msg_type, payload);
        stream.write_all(&pkt).await?;
        Ok(())
    }
}

#[async_trait]
impl StreamTarget for ShoutcastV2Client {
    async fn connect(&mut self) -> Result<()> {
        let stream = connect_tcp_with_keepalive(
            &self.profile.host,
            self.profile.port,
            self.profile.vpn_keepalive_secs,
        )
        .await?;
        self.stream = Some(stream);

        // 0x1001: Autenticação Ultravox 2.1 (versão:sid:user:password)
        let auth_payload = format!(
            "2.1:{}:{}:{}",
            self.profile.stream_id, self.profile.username, self.profile.password
        );
        self.send_uvox(0x1001, auth_payload.as_bytes()).await?;

        let mut buf = [0u8; 512];
        let stream_ref = self.stream.as_mut().unwrap();
        let n = tokio::time::timeout(std::time::Duration::from_secs(5), stream_ref.read(&mut buf))
            .await
            .context("Timeout aguardando autenticação Ultravox 2.1")??;
        if n < 7 || buf[0] != 0x5A {
            bail!("Resposta inválida do servidor Shoutcast v2");
        }

        // 0x1002: Setup de codec e taxa
        let setup_payload = format!(
            "audio/mpeg:{}:{}",
            self.bitrate_kbps * 1000,
            self.sample_rate
        );
        self.send_uvox(0x1002, setup_payload.as_bytes()).await?;

        // 0x1100: Icy metadata básica
        let icy_name = format!("icy-name:{}", self.profile.station_name);
        self.send_uvox(0x1100, icy_name.as_bytes()).await?;

        // 0x1040: Standby / Ready to stream
        self.send_uvox(0x1040, b"1").await?;

        Ok(())
    }

    async fn send_audio(&mut self, chunk: &[u8]) -> Result<()> {
        // Ultravox limita payload a 16377 bytes por frame
        for part in chunk.chunks(16000) {
            self.send_uvox(0x7000, part).await?;
        }
        Ok(())
    }

    async fn update_metadata(&self, song: &str) -> Result<()> {
        let url = format!(
            "http://{}:{}/admin.cgi?sid={}&pass={}&mode=updinfo&song={}",
            self.profile.host,
            self.profile.port,
            self.profile.stream_id,
            urlencoding::encode(&self.profile.password),
            urlencoding::encode(song)
        );
        self.http
            .get(url)
            .header("User-Agent", "Mozilla/5.0 (WebRadioStudio)")
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }

    async fn fetch_listeners(&self) -> Result<Option<u32>> {
        #[derive(Deserialize)]
        struct Sc2Stats {
            currentlisteners: Option<u32>,
        }
        let url = format!(
            "http://{}:{}/stats?sid={}&json=1",
            self.profile.host, self.profile.port, self.profile.stream_id
        );
        let stats: Sc2Stats = self.http.get(url).send().await?.json().await?;
        Ok(stats.currentlisteners)
    }

    async fn disconnect(&mut self) -> Result<()> {
        if let Some(mut stream) = self.stream.take() {
            let _ = stream.flush().await;
            let _ = stream.shutdown().await;
        }
        Ok(())
    }
}
