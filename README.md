<div align="center">

<img src="docs/assets/logo.svg" alt="Web Rádio Studio — Live Broadcast Console" width="160">

# radiowebfacility

**Modern Rust live broadcast studio for Icecast2 (VPN-resilient) & Shoutcast v1/v2**

[![Rust](https://img.shields.io/badge/rust-2024_edition-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/status-active_dev-blue)](#-progress)
[![Tooling](https://img.shields.io/badge/managed_by-mise-7c3aed)](https://mise.jdx.dev/)
[![Platforms](https://img.shields.io/badge/platforms-Linux_(PipeWire_%2F_ALSA)-lightgrey)](#-building)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)

_Go live over VPN in one click — real-time DSP mixer, MP3 encoder,<br>instant fuzzy library, and seamless Auto-DJ handoff._

**English** · [Português](README.pt-BR.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [中文](README.zh-CN.md) · [Русский](README.ru.md)

</div>

---

<div align="center">
  <img src="docs/assets/screenshot.png" alt="Web Rádio Studio v1.0.0" width="820">
</div>

## 🎙️ About

**radiowebfacility** (*Web Rádio Studio*) is a lightweight, native desktop broadcast console written in **Rust** for internet radio stations running **Icecast2** (including servers behind a **VPN**) and **Shoutcast (v1 & v2)**.

- 🌐 **Multi-protocol streaming**: Native **Icecast2** (`HTTP PUT` with `SOURCE` fallback, `/admin/metadata`, `/status-json.xsl`), **Shoutcast v1** (ICY `port + 1`, `/admin.cgi`, `/7.html`), and **Shoutcast v2** (Ultravox `0x5A` binary framing + `/stats?json=1`).
- 🔒 **Built for VPN reliability**: Decoupled network jitter buffer, aggressive TCP keepalive (`socket2`), and automatic exponential-backoff reconnection so tunnel hiccups never freeze your audio engine.
- 🎚️ **Real-time DSP mixer**: Lock-free `rtrb` audio pipeline with **VOZ** (microphone via `cpal`/PipeWire/ALSA) and **MÚSICA** channels, dB/% faders, `MUTE` toggles, 24-segment LED VU meters, soft limiter on **MASTER**, and **MP3** encoding (`libmp3lame`, 96–320 kbps).
- ⚡ **Instant fuzzy library (`Ctrl + P`)**: Asynchronous folder scanner (`walkdir` + `lofty` ID3/Vorbis tags) paired with `nucleo-matcher` for sub-millisecond search across thousands of tracks.
- 🤖 **Auto-DJ & seamless fallback**: Queue management with `AUTO` mode, shuffle/repeat, and automatic *Now Playing* metadata updates — designed to take over `/live` cleanly (`fallback-override=1`) and hand listeners back to `/radio` when you sign off.

> [!TIP]
> Everything — including the Rust toolchain itself — is managed declaratively via [`mise.toml`](mise.toml). No manual `rustup` setup required.

---

## 📊 Progress

| Area | Status | Details |
|---|:---:|---|
| `mise` toolchain & workspace | ✅ | Rust `stable`, tasks (`check`, `test`, `build`, `run`) in [`mise.toml`](mise.toml) |
| Server profiles & config | ✅ | Multi-profile TOML persistence (`Icecast2`, `ShoutcastV1`, `ShoutcastV2`) |
| **Icecast2** client | ✅ | `PUT` / `SOURCE`, metadata updates, listener polling, VPN keepalive |
| **Shoutcast v1 & v2** clients | ✅ | ICY (`port + 1`) and Ultravox 2.1 (`0x5A` framing) + stats polling |
| Real-time DSP mixer & MP3 | ✅ | `cpal` capture/monitor, `symphonia` + `rubato` 44.1 kHz, `mp3lame-encoder` |
| Fuzzy library & `AUTO` queue | ✅ | `lofty` metadata, `nucleo-matcher` (`Ctrl + P`), shuffle/repeat/reorder |
| Desktop UI (`egui`) | ✅ | Live panel, LED VU meters, vertical faders, browser, player & settings |
| Protocol integration tests | ✅ | Unit tests for DSP/limiter + TCP mock servers for Icecast2 & Shoutcast v1/v2 |

<sub>✅ done · 🟡 partial · ⏳ planned</sub>

---

## 🧭 Roadmap

```
Phase 1  Foundation & mise setup ........... ✅
Phase 2  Icecast2 & Shoutcast streaming .... ✅
Phase 3  Real-time audio mixer & MP3 ....... ✅
Phase 4  Fuzzy library & Auto-DJ queue ..... ✅
Phase 5  Web Rádio Studio UI (egui) ........ ✅
Phase 6  Protocol mocks & packaging ........ ✅  ← complete
```

---

## 🔧 Building

Install system audio/encoder libraries on Arch Linux / Omarchy:

```bash
sudo pacman -S --needed pkgconf alsa-lib pipewire-alsa lame
```

Clone the repository and let `mise` install Rust and run the app:

```bash
git clone https://github.com/pedryvo/radiowebfacility.git
cd radiowebfacility
mise trust
mise install
mise run run
```

Useful `mise` tasks:

```bash
mise run check   # cargo fmt --check && cargo clippy --all-targets -- -D warnings
mise run test    # cargo test
mise run build   # target/release/radiowebfacility
```

---

## ⚙️ Configuration

Settings and server profiles are stored in:

| | Path |
|---|---|
| Config & server profiles | `~/.config/radiowebfacility/config.toml` |

Open **⚙ Config** in the top bar to switch between **Icecast2**, **Shoutcast v1**, and **Shoutcast v2** profiles, configure VPN host/port/mountpoint, select your microphone and monitor output devices, or change the MP3 bitrate (`96`–`320 kbps`).

---

## 📄 License

Distributed under the [GNU General Public License v3.0](LICENSE) (`GPL-3.0-or-later`).
