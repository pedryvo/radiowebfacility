<div align="center">

<img src="docs/assets/logo.svg" alt="Web Rádio Studio — Live-Sendestudio" width="160">

# radiowebfacility

**Modernes Live-Sendestudio in Rust für Icecast2 (VPN-resilient) & Shoutcast v1/v2**

[![Rust](https://img.shields.io/badge/rust-2024_edition-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/status-in_entwicklung-blue)](#-fortschritt)
[![Tooling](https://img.shields.io/badge/verwaltet_mit-mise-7c3aed)](https://mise.jdx.dev/)
[![Platforms](https://img.shields.io/badge/plattformen-Linux_(PipeWire_%2F_ALSA)-lightgrey)](#-kompilieren)
[![License: GPL-3.0](https://img.shields.io/badge/lizenz-GPL--3.0--or--later-blue)](LICENSE)

_Mit einem Klick über VPN live gehen — Echtzeit-DSP-Mixer, MP3-Encoder,<br>sofortige Fuzzy-Mediathek und nahtlose Auto-DJ-Übergabe._

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md) · [Italiano](README.it.md) · **Deutsch** · [Français](README.fr.md) · [中文](README.zh-CN.md) · [Русский](README.ru.md)

</div>

---

<div align="center">
  <img src="docs/assets/screenshot.png" alt="Web Rádio Studio v1.0.0" width="820">
</div>

## 🎙️ Über das Projekt

**radiowebfacility** (*Web Rádio Studio*) ist eine leichtgewichtige, native Desktop-Sendekonsole in **Rust** für Internetradios mit **Icecast2** (auch hinter einem **VPN**) und **Shoutcast (v1 & v2)**.

- 🌐 **Multi-Protokoll-Streaming**: Natives **Icecast2** (`HTTP PUT` mit `SOURCE`-Fallback, `/admin/metadata`, `/status-json.xsl`), **Shoutcast v1** (ICY `Port + 1`, `/admin.cgi`, `/7.html`) und **Shoutcast v2** (Ultravox `0x5A` Binär-Framing + `/stats?json=1`).
- 🔒 **Für VPN gebaut**: Entkoppelter Netzwerk-Jitter-Puffer, aggressives TCP-Keepalive (`socket2`) und automatische Wiederverbindung mit exponentiellem Backoff, damit Tunnel-Schwankungen das Audio nicht einfrieren.
- 🎚️ **Echtzeit-DSP-Mixer**: Lock-free `rtrb`-Audiopipeline mit **VOZ** (Mikrofon über `cpal`/PipeWire/ALSA) und **MÚSICA**-Kanälen, dB/%-Fadern, `MUTE`-Tasten, 24-Segment-LED-VU-Metern, Soft-Limiter auf **MASTER** und **MP3**-Encoding (`libmp3lame`, 96–320 kbps).
- ⚡ **Sofortige Fuzzy-Suche (`Ctrl + P`)**: Asynchroner Ordner-Scanner (`walkdir` + ID3/Vorbis-Tags über `lofty`) kombiniert mit `nucleo-matcher` für Millisekunden-Suche in tausenden Titeln.
- 🤖 **Auto-DJ & nahtloser Fallback**: Warteschlange mit `AUTO`-Modus, Zufallswiedergabe/Wiederholung und automatischen *Now Playing*-Metadaten — übernimmt `/live` (`fallback-override=1`) und gibt Hörer beim Beenden sauber an `/radio` zurück.

> [!TIP]
> Alles — einschließlich der Rust-Toolchain — wird deklarativ über [`mise.toml`](mise.toml) verwaltet. Kein manuelles `rustup`-Setup nötig.

---

## 📊 Fortschritt

| Bereich | Status | Details |
|---|:---:|---|
| `mise`-Toolchain & Workspace | ✅ | Rust `stable`, Tasks (`check`, `test`, `build`, `run`) in [`mise.toml`](mise.toml) |
| Serverprofile & Konfiguration | ✅ | Multi-Profil-TOML-Speicherung (`Icecast2`, `ShoutcastV1`, `ShoutcastV2`) |
| **Icecast2**-Client | ✅ | `PUT` / `SOURCE`, Metadaten, Hörerabfrage, VPN-Keepalive |
| **Shoutcast v1 & v2**-Clients | ✅ | ICY (`Port + 1`) und Ultravox 2.1 (`0x5A`) + Statistiken |
| Echtzeit-DSP-Mixer & MP3 | ✅ | `cpal` Aufnahme/Monitor, `symphonia` + `rubato` 44.1 kHz, `mp3lame-encoder` |
| Fuzzy-Mediathek & `AUTO`-Queue | ✅ | `lofty`-Tags, `nucleo-matcher` (`Ctrl + P`), Shuffle/Repeat |
| Desktop-UI (`egui`) | ✅ | Live-Panel, LED-VU-Meter, vertikale Fader, Browser, Player & Einstellungen |
| Protokoll-Mock-Tests | 🟡 | DSP-Unit-Tests fertig; TCP-Mock-Servertests geplant |

<sub>✅ fertig · 🟡 teilweise · ⏳ geplant</sub>

---

## 🧭 Roadmap

```
Phase 1  Grundlage & mise-Setup ............ ✅
Phase 2  Icecast2- & Shoutcast-Streaming ... ✅
Phase 3  Echtzeit-Audiomixer & MP3 ......... ✅
Phase 4  Fuzzy-Mediathek & Auto-DJ-Queue ... ✅
Phase 5  Web Rádio Studio UI (egui) ........ ✅
Phase 6  Protokoll-Mocks & Paketierung ..... 🚧  ← wir sind hier
```

---

## 🔧 Kompilieren

System-Audio- und Encoder-Bibliotheken unter Arch Linux / Omarchy installieren:

```bash
sudo pacman -S --needed pkgconf alsa-lib pipewire-alsa lame
```

Repository klonen und Rust via `mise` installieren und starten:

```bash
git clone https://github.com/pedryvo/radiowebfacility.git
cd radiowebfacility
mise trust
mise install
mise run run
```

Nützliche `mise`-Tasks:

```bash
mise run check   # cargo fmt --check && cargo clippy --all-targets -- -D warnings
mise run test    # cargo test
mise run build   # target/release/radiowebfacility
```

---

## ⚙️ Konfiguration

Einstellungen und Serverprofile werden gespeichert unter:

| | Pfad |
|---|---|
| Konfiguration & Serverprofile | `~/.config/radiowebfacility/config.toml` |

---

## 📄 Lizenz

Veröffentlicht unter der [GNU General Public License v3.0](LICENSE) (`GPL-3.0-or-later`).
