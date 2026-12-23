use anyhow::{Context, Result, bail};
use async_trait::async_trait;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::config::ServerProfile;
use crate::stream::{StreamTarget, connect_tcp_with_keepalive};

pub struct ShoutcastV1Client {
    profile: ServerProfile,
    bitrate_kbps: u32,
    stream: Option<TcpStream>,
    http: reqwest::Client,
}

impl ShoutcastV1Client {
    pub fn new(profile: ServerProfile, bitrate_kbps: u32) -> Self {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .unwrap_or_default();

        Self {
            profile,
            bitrate_kbps,
            stream: None,
            http,
        }
    }
}

#[async_trait]
impl StreamTarget for ShoutcastV1Client {
    async fn connect(&mut self) -> Result<()> {
        // Shoutcast v1 aceita fontes na porta configurada + 1
        let source_port = self.profile.port.saturating_add(1);
        let mut stream = connect_tcp_with_keepalive(
            &self.profile.host,
            source_port,
            self.profile.vpn_keepalive_secs,
        )
        .await?;

        let pass_line = format!("{}\r\n", self.profile.password);
        stream.write_all(pass_line.as_bytes()).await?;

        let mut buf = [0u8; 512];
        let n = tokio::time::timeout(std::time::Duration::from_secs(5), stream.read(&mut buf))
            .await
            .context("Timeout aguardando OK2 do Shoutcast v1")??;
        let resp = String::from_utf8_lossy(&buf[..n]);
        if !resp.contains("OK2") {
            bail!("Senha recusada pelo Shoutcast v1: {}", resp.trim());
        }

        let public = if self.profile.public { "1" } else { "0" };
        let headers = format!(
            "icy-name:{}\r\n\
             icy-genre:{}\r\n\
             icy-url:{}\r\n\
             icy-pub:{public}\r\n\
             icy-br:{}\r\n\
             content-type:audio/mpeg\r\n\r\n",
            self.profile.station_name, self.profile.genre, self.profile.url, self.bitrate_kbps
        );
        stream.write_all(headers.as_bytes()).await?;
        self.stream = Some(stream);
        Ok(())
    }

    async fn send_audio(&mut self, chunk: &[u8]) -> Result<()> {
        let stream = self.stream.as_mut().context("Shoutcast v1 não conectado")?;
        stream.write_all(chunk).await?;
        Ok(())
    }

    async fn update_metadata(&self, song: &str) -> Result<()> {
        let url = format!(
            "http://{}:{}/admin.cgi?pass={}&mode=updinfo&song={}",
            self.profile.host,
            self.profile.port,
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
        let url = format!("http://{}:{}/7.html", self.profile.host, self.profile.port);
        let body = self
            .http
            .get(url)
            .header("User-Agent", "Mozilla/5.0 (WebRadioStudio)")
            .send()
            .await?
            .text()
            .await?;

        // Formato 7.html: <html><body>12,1,20,100,12,192,Musica</body></html>
        let cleaned = body
            .split("<body>")
            .nth(1)
            .and_then(|s| s.split("</body>").next())
            .unwrap_or(&body);
        let count = cleaned
            .split(',')
            .next()
            .and_then(|s| s.trim().parse::<u32>().ok());
        Ok(count)
    }

    async fn disconnect(&mut self) -> Result<()> {
        if let Some(mut stream) = self.stream.take() {
            let _ = stream.flush().await;
            let _ = stream.shutdown().await;
        }
        Ok(())
    }
}
