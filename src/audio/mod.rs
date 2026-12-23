use anyhow::Result;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use rtrb::RingBuffer;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc as std_mpsc};
use std::time::{Duration, Instant};
use tokio::sync::mpsc as tokio_mpsc;
use tracing::{error, info, warn};

use crate::audio::decoder::{TARGET_SAMPLE_RATE, decode_file_to_ring};
use crate::audio::encoder::{gain_from_slider, run_encoder_loop, soft_limit};
use crate::config::{AudioConfig, MusicSourceMode};

pub mod decoder;
pub mod encoder;

#[derive(Debug, Clone)]
pub struct MonitorSourceInfo {
    pub name: String,
    pub description: String,
}

#[derive(Debug)]
pub struct AudioTelemetry {
    pub mic_peak: AtomicU32,
    pub music_peak: AtomicU32,
    pub desktop_peak: AtomicU32,
    pub master_peak_l: AtomicU32,
    pub master_peak_r: AtomicU32,
    pub elapsed_ms: AtomicU64,
    pub duration_ms: AtomicU64,
    pub is_playing: AtomicBool,
    pub is_paused: AtomicBool,
    pub ducking_active: AtomicBool,
    pub seek_req_ms: AtomicU64,
    pub track_finished_seq: AtomicU64,
    pub mic_status: Mutex<String>,
    pub output_status: Mutex<String>,
    pub desktop_status: Mutex<String>,
}

impl Default for AudioTelemetry {
    fn default() -> Self {
        Self {
            mic_peak: AtomicU32::new(0.0f32.to_bits()),
            music_peak: AtomicU32::new(0.0f32.to_bits()),
            desktop_peak: AtomicU32::new(0.0f32.to_bits()),
            master_peak_l: AtomicU32::new(0.0f32.to_bits()),
            master_peak_r: AtomicU32::new(0.0f32.to_bits()),
            elapsed_ms: AtomicU64::new(0),
            duration_ms: AtomicU64::new(0),
            is_playing: AtomicBool::new(false),
            is_paused: AtomicBool::new(false),
            ducking_active: AtomicBool::new(false),
            seek_req_ms: AtomicU64::new(u64::MAX),
            track_finished_seq: AtomicU64::new(0),
            mic_status: Mutex::new("Inicializando...".to_string()),
            output_status: Mutex::new("Inicializando...".to_string()),
            desktop_status: Mutex::new("Aguardando modo Saída do PC".to_string()),
        }
    }
}

impl AudioTelemetry {
    pub fn set_peak(atom: &AtomicU32, val: f32) {
        let clamped = val.clamp(0.0, 1.0);
        let prev = f32::from_bits(atom.load(Ordering::Relaxed));
        let next = if clamped > prev { clamped } else { prev * 0.92 };
        atom.store(next.to_bits(), Ordering::Relaxed);
    }

    pub fn get_peak(atom: &AtomicU32) -> f32 {
        f32::from_bits(atom.load(Ordering::Relaxed))
    }
}

#[derive(Debug)]
pub struct MixerControls {
    pub mic_gain_pct: AtomicU32,
    pub music_gain_pct: AtomicU32,
    pub mic_muted: AtomicBool,
    pub music_muted: AtomicBool,
    pub monitor_mic: AtomicBool,
    pub auto_ducking: AtomicBool,
    pub source_mode: AtomicU8,
    pub desktop_monitor_device: Mutex<Option<String>>,
}

impl MixerControls {
    pub fn from_config(cfg: &AudioConfig) -> Self {
        Self {
            mic_gain_pct: AtomicU32::new(cfg.mic_gain.to_bits()),
            music_gain_pct: AtomicU32::new(cfg.music_gain.to_bits()),
            mic_muted: AtomicBool::new(cfg.mic_muted),
            music_muted: AtomicBool::new(cfg.music_muted),
            monitor_mic: AtomicBool::new(cfg.monitor_mic),
            auto_ducking: AtomicBool::new(cfg.auto_ducking),
            source_mode: AtomicU8::new(match cfg.source_mode {
                MusicSourceMode::Player => 0,
                MusicSourceMode::DesktopMix => 1,
            }),
            desktop_monitor_device: Mutex::new(cfg.desktop_monitor_device.clone()),
        }
    }

    pub fn source_mode(&self) -> MusicSourceMode {
        if self.source_mode.load(Ordering::Relaxed) == 1 {
            MusicSourceMode::DesktopMix
        } else {
            MusicSourceMode::Player
        }
    }

    pub fn set_source_mode(&self, mode: MusicSourceMode) {
        self.source_mode.store(
            match mode {
                MusicSourceMode::Player => 0,
                MusicSourceMode::DesktopMix => 1,
            },
            Ordering::Relaxed,
        );
    }

    pub fn mic_gain(&self) -> f32 {
        f32::from_bits(self.mic_gain_pct.load(Ordering::Relaxed))
    }

    pub fn set_mic_gain(&self, pct: f32) {
        self.mic_gain_pct
            .store(pct.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn music_gain(&self) -> f32 {
        f32::from_bits(self.music_gain_pct.load(Ordering::Relaxed))
    }

    pub fn set_music_gain(&self, pct: f32) {
        self.music_gain_pct
            .store(pct.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }
}

pub enum PlayerCommand {
    PlayFile(PathBuf),
    TogglePause,
    Stop,
    Seek(f32),
}

pub struct AudioEngine {
    pub telemetry: Arc<AudioTelemetry>,
    pub controls: Arc<MixerControls>,
    player_tx: std_mpsc::Sender<PlayerCommand>,
    _mic_stream: Option<Stream>,
    _monitor_stream: Option<Stream>,
    shutdown: Arc<AtomicBool>,
}

impl AudioEngine {
    pub fn start(cfg: &AudioConfig, net_audio_tx: tokio_mpsc::Sender<Vec<u8>>) -> Self {
        let telemetry = Arc::new(AudioTelemetry::default());
        let controls = Arc::new(MixerControls::from_config(cfg));
        let shutdown = Arc::new(AtomicBool::new(false));

        let (mic_prod, mut mic_cons) = RingBuffer::<f32>::new(TARGET_SAMPLE_RATE as usize * 2);
        let (music_prod, mut music_cons) = RingBuffer::<f32>::new(TARGET_SAMPLE_RATE as usize * 4);
        let (desktop_prod, mut desktop_cons) =
            RingBuffer::<f32>::new(TARGET_SAMPLE_RATE as usize * 4);
        let (mut enc_prod, enc_cons) = RingBuffer::<f32>::new(TARGET_SAMPLE_RATE as usize * 4);
        let (mut mon_prod, mut mon_cons) = RingBuffer::<f32>::new(TARGET_SAMPLE_RATE as usize * 2);

        // 1. Captura de microfone via cpal
        let mic_stream = match start_mic_capture(cfg.mic_device.as_deref(), mic_prod) {
            Ok((s, desc)) => {
                *telemetry.mic_status.lock().unwrap() = format!("Ativo: {desc}");
                Some(s)
            }
            Err(err) => {
                warn!("Microfone indisponível: {err:#}");
                *telemetry.mic_status.lock().unwrap() = format!("Indisponível: {err}");
                None
            }
        };

        // 2. Saída de monitoramento local via cpal
        let monitor_stream = match start_monitor_output(cfg.monitor_device.as_deref(), move |out| {
            let avail = mon_cons.slots().min(out.len());
            if avail > 0
                && let Ok(chunk) = mon_cons.read_chunk(avail)
            {
                let (s1, s2) = chunk.as_slices();
                out[..s1.len()].copy_from_slice(s1);
                out[s1.len()..s1.len() + s2.len()].copy_from_slice(s2);
                chunk.commit_all();
            }
            for s in &mut out[avail..] {
                *s = 0.0;
            }
        }) {
            Ok((s, desc)) => {
                *telemetry.output_status.lock().unwrap() = format!("Ativo: {desc}");
                Some(s)
            }
            Err(err) => {
                warn!("Saída de áudio local indisponível: {err:#}");
                *telemetry.output_status.lock().unwrap() = format!("Indisponível: {err}");
                None
            }
        };

        // 3. Thread do Decoder (Player)
        let (player_tx, player_rx) = std_mpsc::channel::<PlayerCommand>();
        let dec_tel = telemetry.clone();
        let dec_shutdown = shutdown.clone();
        std::thread::Builder::new()
            .name("audio-decoder".into())
            .spawn(move || {
                run_decoder_thread(player_rx, music_prod, dec_tel, dec_shutdown);
            })
            .expect("spawn audio-decoder");

        // 4. Thread do Encoder MP3
        let enc_shutdown = shutdown.clone();
        let bitrate = cfg.bitrate_kbps;
        std::thread::Builder::new()
            .name("mp3-encoder".into())
            .spawn(move || {
                run_encoder_loop(
                    enc_cons,
                    net_audio_tx,
                    bitrate,
                    TARGET_SAMPLE_RATE,
                    enc_shutdown,
                );
            })
            .expect("spawn mp3-encoder");

        // 4b. Thread de captura da Saída Geral do PC (PipeWire / PulseAudio monitor)
        let desk_ctrl = controls.clone();
        let desk_tel = telemetry.clone();
        let desk_shutdown = shutdown.clone();
        std::thread::Builder::new()
            .name("desktop-capture".into())
            .spawn(move || {
                run_desktop_capture_thread(desktop_prod, desk_ctrl, desk_tel, desk_shutdown);
            })
            .expect("spawn desktop-capture");

        // 5. Thread do Mixer em tempo real (pacer de 10ms = 441 frames estéreo)
        let mix_tel = telemetry.clone();
        let mix_ctrl = controls.clone();
        let mix_shutdown = shutdown.clone();
        std::thread::Builder::new()
            .name("dsp-mixer".into())
            .spawn(move || {
                const BLOCK_FRAMES: usize = 441; // 10ms @ 44.1kHz
                const BLOCK_SAMPLES: usize = BLOCK_FRAMES * 2;
                let mut next_tick = Instant::now();
                let mut duck_env = 1.0f32;
                let mut duck_hold_blocks: u32 = 0;

                while !mix_shutdown.load(Ordering::Relaxed) {
                    next_tick += Duration::from_millis(10);

                    let mic_muted = mix_ctrl.mic_muted.load(Ordering::Relaxed);
                    let music_muted = mix_ctrl.music_muted.load(Ordering::Relaxed);
                    let monitor_mic = mix_ctrl.monitor_mic.load(Ordering::Relaxed);
                    let auto_ducking = mix_ctrl.auto_ducking.load(Ordering::Relaxed);
                    let mic_g = if mic_muted {
                        0.0
                    } else {
                        gain_from_slider(mix_ctrl.mic_gain())
                    };
                    let base_music_g = if music_muted {
                        0.0
                    } else {
                        gain_from_slider(mix_ctrl.music_gain())
                    };

                    let mut mic_buf = [0.0f32; BLOCK_SAMPLES];
                    let mic_avail = mic_cons.slots().min(BLOCK_SAMPLES);
                    if mic_avail > 0
                        && let Ok(chunk) = mic_cons.read_chunk(mic_avail)
                    {
                        let (s1, s2) = chunk.as_slices();
                        mic_buf[..s1.len()].copy_from_slice(s1);
                        mic_buf[s1.len()..s1.len() + s2.len()].copy_from_slice(s2);
                        chunk.commit_all();
                    }

                    let mut mus_buf = [0.0f32; BLOCK_SAMPLES];
                    let is_desktop_mix = mix_ctrl.source_mode() == MusicSourceMode::DesktopMix;
                    let active_cons = if is_desktop_mix {
                        &mut desktop_cons
                    } else {
                        &mut music_cons
                    };
                    let mus_avail = active_cons.slots().min(BLOCK_SAMPLES);
                    if mus_avail > 0
                        && let Ok(chunk) = active_cons.read_chunk(mus_avail)
                    {
                        let (s1, s2) = chunk.as_slices();
                        mus_buf[..s1.len()].copy_from_slice(s1);
                        mus_buf[s1.len()..s1.len() + s2.len()].copy_from_slice(s2);
                        chunk.commit_all();
                    }

                    // Calcula pico bruto do microfone para acionar auto-ducking
                    let mut raw_mic_peak = 0.0f32;
                    for i in 0..BLOCK_FRAMES {
                        let idx_l = i * 2;
                        let idx_r = idx_l + 1;
                        raw_mic_peak = raw_mic_peak
                            .max((mic_buf[idx_l] * mic_g).abs())
                            .max((mic_buf[idx_r] * mic_g).abs());
                    }

                    if auto_ducking && !mic_muted && raw_mic_peak > 0.03 {
                        duck_hold_blocks = 35; // ~350ms hold após parar de falar
                    } else {
                        duck_hold_blocks = duck_hold_blocks.saturating_sub(1);
                    }
                    let target_duck = if auto_ducking && duck_hold_blocks > 0 {
                        0.28
                    } else {
                        1.0
                    };
                    mix_tel
                        .ducking_active
                        .store(auto_ducking && duck_hold_blocks > 0, Ordering::Relaxed);
                    let coeff = if target_duck < duck_env { 0.25 } else { 0.04 };
                    duck_env += (target_duck - duck_env) * coeff;
                    let music_g = base_music_g * duck_env;

                    let mut enc_out = [0.0f32; BLOCK_SAMPLES];
                    let mut mon_out = [0.0f32; BLOCK_SAMPLES];
                    let mut mic_peak = 0.0f32;
                    let mut mus_peak = 0.0f32;
                    let mut master_l_peak = 0.0f32;
                    let mut master_r_peak = 0.0f32;

                    for i in 0..BLOCK_FRAMES {
                        let idx_l = i * 2;
                        let idx_r = idx_l + 1;

                        let ml = mic_buf[idx_l] * mic_g;
                        let mr = mic_buf[idx_r] * mic_g;
                        let ul = mus_buf[idx_l] * music_g;
                        let ur = mus_buf[idx_r] * music_g;

                        mic_peak = mic_peak.max(ml.abs()).max(mr.abs());
                        mus_peak = mus_peak.max(ul.abs()).max(ur.abs());

                        let out_l = soft_limit(ml + ul);
                        let out_r = soft_limit(mr + ur);

                        master_l_peak = master_l_peak.max(out_l.abs());
                        master_r_peak = master_r_peak.max(out_r.abs());

                        enc_out[idx_l] = out_l;
                        enc_out[idx_r] = out_r;

                        // Se estiver capturando a Saída Geral do PC, não retorna ela para o monitor local (evita microfonia/eco)
                        mon_out[idx_l] = if is_desktop_mix {
                            if monitor_mic { soft_limit(ml) } else { 0.0 }
                        } else if monitor_mic {
                            out_l
                        } else {
                            soft_limit(ul)
                        };
                        mon_out[idx_r] = if is_desktop_mix {
                            if monitor_mic { soft_limit(mr) } else { 0.0 }
                        } else if monitor_mic {
                            out_r
                        } else {
                            soft_limit(ur)
                        };
                    }

                    AudioTelemetry::set_peak(&mix_tel.mic_peak, mic_peak);
                    AudioTelemetry::set_peak(&mix_tel.music_peak, mus_peak);
                    AudioTelemetry::set_peak(&mix_tel.master_peak_l, master_l_peak);
                    AudioTelemetry::set_peak(&mix_tel.master_peak_r, master_r_peak);

                    if enc_prod.slots() >= BLOCK_SAMPLES
                        && let Ok(mut chunk) = enc_prod.write_chunk(BLOCK_SAMPLES)
                    {
                        let (s1, s2) = chunk.as_mut_slices();
                        s1.copy_from_slice(&enc_out[..s1.len()]);
                        s2.copy_from_slice(&enc_out[s1.len()..]);
                        chunk.commit_all();
                    }

                    if mon_prod.slots() >= BLOCK_SAMPLES
                        && let Ok(mut chunk) = mon_prod.write_chunk(BLOCK_SAMPLES)
                    {
                        let (s1, s2) = chunk.as_mut_slices();
                        s1.copy_from_slice(&mon_out[..s1.len()]);
                        s2.copy_from_slice(&mon_out[s1.len()..]);
                        chunk.commit_all();
                    }

                    let now = Instant::now();
                    if next_tick > now {
                        std::thread::sleep(next_tick - now);
                    } else {
                        next_tick = now;
                    }
                }
            })
            .expect("spawn dsp-mixer");

        Self {
            telemetry,
            controls,
            player_tx,
            _mic_stream: mic_stream,
            _monitor_stream: monitor_stream,
            shutdown,
        }
    }

    pub fn play_file(&self, path: PathBuf) {
        let _ = self.player_tx.send(PlayerCommand::PlayFile(path));
    }

    pub fn toggle_pause(&self) {
        let _ = self.player_tx.send(PlayerCommand::TogglePause);
    }

    pub fn stop_playback(&self) {
        let _ = self.player_tx.send(PlayerCommand::Stop);
    }

    pub fn seek_fraction(&self, frac: f32) {
        let _ = self
            .player_tx
            .send(PlayerCommand::Seek(frac.clamp(0.0, 1.0)));
    }
}

impl Drop for AudioEngine {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Relaxed);
    }
}

fn run_decoder_thread(
    rx: std_mpsc::Receiver<PlayerCommand>,
    music_prod: rtrb::Producer<f32>,
    telemetry: Arc<AudioTelemetry>,
    shutdown: Arc<AtomicBool>,
) {
    let mut current_stop = Arc::new(AtomicBool::new(false));
    let pause_flag = Arc::new(AtomicBool::new(false));
    let mut active_worker: Option<std::thread::JoinHandle<()>> = None;

    let (done_tx, done_rx) = std_mpsc::channel::<()>();
    let (prod_back_tx, prod_back_rx) = std_mpsc::channel::<rtrb::Producer<f32>>();
    let mut prod_slot = Some(music_prod);

    while !shutdown.load(Ordering::Relaxed) {
        while let Ok(()) = done_rx.try_recv() {
            telemetry.is_playing.store(false, Ordering::Relaxed);
            telemetry.track_finished_seq.fetch_add(1, Ordering::Relaxed);
        }
        while let Ok(p) = prod_back_rx.try_recv() {
            prod_slot = Some(p);
        }

        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(PlayerCommand::PlayFile(path)) => {
                current_stop.store(true, Ordering::Relaxed);
                if let Some(handle) = active_worker.take() {
                    let _ = handle.join();
                }
                while let Ok(p) = prod_back_rx.try_recv() {
                    prod_slot = Some(p);
                }

                let Some(mut prod) = prod_slot.take() else {
                    continue;
                };

                current_stop = Arc::new(AtomicBool::new(false));
                pause_flag.store(false, Ordering::Relaxed);
                telemetry.is_playing.store(true, Ordering::Relaxed);
                telemetry.is_paused.store(false, Ordering::Relaxed);
                telemetry.elapsed_ms.store(0, Ordering::Relaxed);

                let stop_c = current_stop.clone();
                let pause_c = pause_flag.clone();
                let tel_c = telemetry.clone();
                let done_c = done_tx.clone();
                let back_c = prod_back_tx.clone();

                let handle = std::thread::spawn(move || {
                    match decode_file_to_ring(
                        &path,
                        &mut prod,
                        &stop_c,
                        &pause_c,
                        &tel_c.seek_req_ms,
                        &tel_c.elapsed_ms,
                        &tel_c.duration_ms,
                    ) {
                        Ok(true) => {
                            let _ = done_c.send(());
                        }
                        Ok(false) => {}
                        Err(err) => {
                            error!("Erro decodificando {}: {err:#}", path.display());
                            let _ = done_c.send(());
                        }
                    }
                    let _ = back_c.send(prod);
                });

                active_worker = Some(handle);
            }
            Ok(PlayerCommand::TogglePause) => {
                let next = !pause_flag.load(Ordering::Relaxed);
                pause_flag.store(next, Ordering::Relaxed);
                telemetry.is_paused.store(next, Ordering::Relaxed);
            }
            Ok(PlayerCommand::Stop) => {
                current_stop.store(true, Ordering::Relaxed);
                pause_flag.store(false, Ordering::Relaxed);
                telemetry.is_playing.store(false, Ordering::Relaxed);
                telemetry.is_paused.store(false, Ordering::Relaxed);
                telemetry.elapsed_ms.store(0, Ordering::Relaxed);
            }
            Ok(PlayerCommand::Seek(frac)) => {
                let dur = telemetry.duration_ms.load(Ordering::Relaxed);
                if dur > 0 {
                    let target_ms = (dur as f32 * frac.clamp(0.0, 1.0)) as u64;
                    telemetry.seek_req_ms.store(target_ms, Ordering::Relaxed);
                }
            }
            Err(std_mpsc::RecvTimeoutError::Timeout) => {}
            Err(std_mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    current_stop.store(true, Ordering::Relaxed);
    if let Some(handle) = active_worker {
        let _ = handle.join();
    }
}

pub fn list_input_devices() -> Vec<String> {
    let host = cpal::default_host();
    host.input_devices()
        .map(|devs| devs.filter_map(|d| d.name().ok()).collect())
        .unwrap_or_default()
}

pub fn list_output_devices() -> Vec<String> {
    let host = cpal::default_host();
    host.output_devices()
        .map(|devs| devs.filter_map(|d| d.name().ok()).collect())
        .unwrap_or_default()
}

pub fn list_monitor_sources() -> Vec<MonitorSourceInfo> {
    if let Ok(out) = Command::new("pactl").args(["list", "sources"]).output() {
        let text = String::from_utf8_lossy(&out.stdout);
        let mut results = Vec::new();
        let mut cur_name: Option<String> = None;
        let mut cur_desc: Option<String> = None;
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("Name:") {
                if let Some(name) = cur_name.take()
                    && name.ends_with(".monitor")
                {
                    let description = cur_desc.take().unwrap_or_else(|| name.clone());
                    results.push(MonitorSourceInfo { name, description });
                }
                cur_name = Some(rest.trim().to_string());
                cur_desc = None;
            } else if let Some(rest) = trimmed.strip_prefix("Description:") {
                cur_desc = Some(rest.trim().to_string());
            }
        }
        if let Some(name) = cur_name
            && name.ends_with(".monitor")
        {
            let description = cur_desc.unwrap_or_else(|| name.clone());
            results.push(MonitorSourceInfo { name, description });
        }
        if !results.is_empty() {
            return results;
        }
    }

    let Ok(out) = Command::new("pactl")
        .args(["list", "short", "sources"])
        .output()
    else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines()
        .filter_map(|line| {
            let name = line.split_whitespace().nth(1)?;
            if name.ends_with(".monitor") {
                Some(MonitorSourceInfo {
                    name: name.to_string(),
                    description: name.to_string(),
                })
            } else {
                None
            }
        })
        .collect()
}

pub fn resolve_default_monitor() -> String {
    if let Ok(out) = Command::new("pactl").arg("get-default-sink").output()
        && out.status.success()
    {
        let sink = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !sink.is_empty() {
            return format!("{sink}.monitor");
        }
    }
    if let Some(first) = list_monitor_sources().into_iter().next() {
        return first.name;
    }
    "@DEFAULT_MONITOR@".to_string()
}

fn run_desktop_capture_thread(
    mut prod: rtrb::Producer<f32>,
    controls: Arc<MixerControls>,
    telemetry: Arc<AudioTelemetry>,
    shutdown: Arc<AtomicBool>,
) {
    let mut child: Option<Child> = None;
    let mut active_dev = String::new();
    let mut byte_buf = [0u8; 441 * 2 * 4]; // 10ms de f32le estéreo @ 44.1kHz

    while !shutdown.load(Ordering::Relaxed) {
        if controls.source_mode() != MusicSourceMode::DesktopMix {
            if let Some(mut c) = child.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
            active_dev.clear();
            *telemetry.desktop_status.lock().unwrap() =
                "Em espera (selecione 'Saída do PC' no Mixer para ativar)".to_string();
            AudioTelemetry::set_peak(&telemetry.desktop_peak, 0.0);
            std::thread::sleep(Duration::from_millis(80));
            continue;
        }

        let configured = controls.desktop_monitor_device.lock().unwrap().clone();
        let target_dev = configured.unwrap_or_else(resolve_default_monitor);

        if child.is_none() || active_dev != target_dev {
            if let Some(mut c) = child.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
            active_dev = target_dev.clone();
            match Command::new("parec")
                .args([
                    "-d",
                    &target_dev,
                    "--format=float32le",
                    "--rate=44100",
                    "--channels=2",
                    "--raw",
                    "--latency-msec=20",
                ])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
            {
                Ok(c) => {
                    info!("Captura da Saída do PC iniciada: {target_dev}");
                    *telemetry.desktop_status.lock().unwrap() =
                        format!("Ativo (parec): {target_dev}");
                    child = Some(c);
                }
                Err(err) => {
                    let hint = if err.kind() == std::io::ErrorKind::NotFound {
                        "Comando 'parec' não encontrado. No Ubuntu/Debian instale: sudo apt install pulseaudio-utils"
                            .to_string()
                    } else {
                        format!("Erro ao iniciar parec ({target_dev}): {err}")
                    };
                    warn!("{hint}");
                    *telemetry.desktop_status.lock().unwrap() = hint;
                    std::thread::sleep(Duration::from_millis(800));
                    continue;
                }
            }
        }

        if let Some(ref mut c) = child
            && let Some(ref mut stdout) = c.stdout
        {
            match stdout.read_exact(&mut byte_buf) {
                Ok(()) => {
                    let samples_needed = byte_buf.len() / 4;
                    let mut peak = 0.0f32;
                    if prod.slots() >= samples_needed
                        && let Ok(mut chunk) = prod.write_chunk(samples_needed)
                    {
                        let (s1, s2) = chunk.as_mut_slices();
                        for (idx, dst) in s1.iter_mut().chain(s2.iter_mut()).enumerate() {
                            let off = idx * 4;
                            let sample = f32::from_le_bytes([
                                byte_buf[off],
                                byte_buf[off + 1],
                                byte_buf[off + 2],
                                byte_buf[off + 3],
                            ]);
                            peak = peak.max(sample.abs());
                            *dst = sample;
                        }
                        chunk.commit_all();
                    }
                    AudioTelemetry::set_peak(&telemetry.desktop_peak, peak);
                }
                Err(_) => {
                    let mut err_msg = String::new();
                    if let Some(ref mut stderr) = c.stderr {
                        let _ = stderr.read_to_string(&mut err_msg);
                    }
                    let _ = c.kill();
                    let _ = c.wait();
                    child = None;
                    let status = if err_msg.trim().is_empty() {
                        format!("Stream encerrado ({target_dev}), tentando reconectar...")
                    } else {
                        format!("Erro PulseAudio/PipeWire: {}", err_msg.trim())
                    };
                    *telemetry.desktop_status.lock().unwrap() = status;
                    std::thread::sleep(Duration::from_millis(400));
                }
            }
        }
    }

    if let Some(mut c) = child {
        let _ = c.kill();
        let _ = c.wait();
    }
}

fn start_mic_capture(
    device_name: Option<&str>,
    mut prod: rtrb::Producer<f32>,
) -> Result<(Stream, String)> {
    let host = cpal::default_host();
    let device = if let Some(name) = device_name {
        host.input_devices()?
            .find(|d| d.name().ok().as_deref() == Some(name))
            .or_else(|| host.default_input_device())
    } else {
        host.default_input_device()
    }
    .ok_or_else(|| anyhow::anyhow!("Nenhum microfone encontrado"))?;

    let supported = device.default_input_config()?;
    let channels = supported.channels() as usize;
    let config: StreamConfig = supported.clone().into();
    let dev_name = device.name().unwrap_or_default();
    let desc = format!("{dev_name} ({} Hz, {} ch)", config.sample_rate.0, channels);
    info!("Microfone ativo: {desc}");

    let err_fn = |err| error!("Erro no stream de microfone: {err}");
    let stream = match supported.sample_format() {
        SampleFormat::F32 => device.build_input_stream(
            &config,
            move |data: &[f32], _| push_mic_samples(data, channels, &mut prod),
            err_fn,
            None,
        )?,
        SampleFormat::I16 => device.build_input_stream(
            &config,
            move |data: &[i16], _| {
                let floats: Vec<f32> = data.iter().map(|&s| s as f32 / i16::MAX as f32).collect();
                push_mic_samples(&floats, channels, &mut prod);
            },
            err_fn,
            None,
        )?,
        _ => anyhow::bail!("Formato de amostra de microfone não suportado"),
    };

    stream.play()?;
    Ok((stream, desc))
}

fn push_mic_samples(data: &[f32], channels: usize, prod: &mut rtrb::Producer<f32>) {
    let frames = data.len() / channels.max(1);
    let needed = frames * 2;
    if prod.slots() < needed {
        return;
    }
    if let Ok(mut chunk) = prod.write_chunk(needed) {
        let (s1, s2) = chunk.as_mut_slices();
        let mut i = 0;
        for out in s1.as_chunks_mut::<2>().0 {
            let base = i * channels;
            out[0] = data[base];
            out[1] = if channels >= 2 {
                data[base + 1]
            } else {
                data[base]
            };
            i += 1;
        }
        for out in s2.as_chunks_mut::<2>().0 {
            let base = i * channels;
            out[0] = data[base];
            out[1] = if channels >= 2 {
                data[base + 1]
            } else {
                data[base]
            };
            i += 1;
        }
        chunk.commit_all();
    }
}

fn start_monitor_output<F>(device_name: Option<&str>, mut fill_fn: F) -> Result<(Stream, String)>
where
    F: FnMut(&mut [f32]) + Send + 'static,
{
    let host = cpal::default_host();
    let device = if let Some(name) = device_name {
        host.output_devices()?
            .find(|d| d.name().ok().as_deref() == Some(name))
            .or_else(|| host.default_output_device())
    } else {
        host.default_output_device()
    }
    .ok_or_else(|| anyhow::anyhow!("Nenhum dispositivo de saída encontrado"))?;

    let dev_desc = format!(
        "{} ({} Hz)",
        device.name().unwrap_or_default(),
        TARGET_SAMPLE_RATE
    );

    let config = StreamConfig {
        channels: 2,
        sample_rate: cpal::SampleRate(TARGET_SAMPLE_RATE),
        buffer_size: cpal::BufferSize::Default,
    };

    let err_fn = |err| error!("Erro no stream de monitoramento: {err}");
    let stream = device.build_output_stream(
        &config,
        move |data: &mut [f32], _| fill_fn(data),
        err_fn,
        None,
    )?;
    stream.play()?;
    Ok((stream, dev_desc))
}
