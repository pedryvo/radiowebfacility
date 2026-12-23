<div align="center">

<img src="docs/assets/logo.svg" alt="Web Rádio Studio — Console di Trasmissione Live" width="160">

# radiowebfacility

**Studio moderno di trasmissione live in Rust per Icecast2 (resiliente su VPN) e Shoutcast v1/v2**

[![Rust](https://img.shields.io/badge/rust-2024_edition-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/status-in_sviluppo-blue)](#-progresso)
[![Tooling](https://img.shields.io/badge/gestito_con-mise-7c3aed)](https://mise.jdx.dev/)
[![Platforms](https://img.shields.io/badge/piattaforme-Linux_(PipeWire_%2F_ALSA)-lightgrey)](#-compilazione)
[![License: GPL-3.0](https://img.shields.io/badge/licenza-GPL--3.0--or--later-blue)](LICENSE)

_Vai in onda su VPN con un clic — mixer DSP in tempo reale, encoder MP3,<br>libreria fuzzy istantanea e passaggio fluido con l'Auto-DJ._

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md) · **Italiano** · [Deutsch](README.de.md) · [Français](README.fr.md) · [中文](README.zh-CN.md) · [Русский](README.ru.md)

</div>

---

<div align="center">
  <img src="docs/assets/screenshot.png" alt="Web Rádio Studio v1.0.0" width="820">
</div>

## 🎙️ Informazioni

**radiowebfacility** (*Web Rádio Studio*) è una console desktop leggera e nativa scritta in **Rust** per web radio che utilizzano **Icecast2** (inclusi server dietro **VPN**) e **Shoutcast (v1 e v2)**.

- 🌐 **Streaming multiprotocollo**: **Icecast2** nativo (`HTTP PUT` con fallback `SOURCE`, `/admin/metadata`, `/status-json.xsl`), **Shoutcast v1** (ICY `porta + 1`, `/admin.cgi`, `/7.html`) e **Shoutcast v2** (framing binario Ultravox `0x5A` + `/stats?json=1`).
- 🔒 **Progettato per VPN**: Buffer di rete disaccoppiato dall'audio in tempo reale, *TCP Keepalive* (`socket2`) e riconnessione automatica con *backoff* esponenziale per evitare blocchi audio in caso di instabilità del tunnel.
- 🎚️ **Mixer DSP in tempo reale**: Pipeline *lock-free* (`rtrb`) con canali **VOZ** (microfono via `cpal`/PipeWire/ALSA) e **MÚSICA**, fader in dB/%, pulsanti `MUTE`, VU meter LED a 24 segmenti, limiter morbido su **MASTER** e codifica **MP3** (`libmp3lame`, 96–320 kbps).
- ⚡ **Libreria fuzzy istantanea (`Ctrl + P`)**: Scansione asincrona delle cartelle (`walkdir` + tag ID3/Vorbis con `lofty`) abbinata a `nucleo-matcher` per cercare in millisecondi tra migliaia di brani.
- 🤖 **Auto-DJ e fallback fluido**: Gestione coda con modalità `AUTO`, riproduzione casuale/ripetizione e aggiornamento automatico dei metadati *Now Playing* — ideale per subentrare su `/live` (`fallback-override=1`) e restituire gli ascoltatori a `/radio` al termine.

> [!TIP]
> Tutto — incluso il compilatore Rust — è gestito in modo dichiarativo tramite [`mise.toml`](mise.toml). Nessuna configurazione manuale di `rustup` richiesta.

---

## 📊 Progresso

| Area | Stato | Dettagli |
|---|:---:|---|
| Toolchain `mise` e workspace | ✅ | Rust `stable`, task (`check`, `test`, `build`, `run`) in [`mise.toml`](mise.toml) |
| Profili server e config | ✅ | Persistenza TOML multiprofilo (`Icecast2`, `ShoutcastV1`, `ShoutcastV2`) |
| Client **Icecast2** | ✅ | `PUT` / `SOURCE`, metadati, conteggio ascoltatori e keepalive VPN |
| Client **Shoutcast v1 e v2** | ✅ | ICY (`porta + 1`) e Ultravox 2.1 (`0x5A`) + statistiche |
| Mixer DSP e MP3 | ✅ | `cpal` acquisizione/monitor, `symphonia` + `rubato` 44.1 kHz, `mp3lame-encoder` |
| Libreria fuzzy e coda `AUTO` | ✅ | Tag `lofty`, `nucleo-matcher` (`Ctrl + P`), shuffle/repeat |
| Interfaccia desktop (`egui`) | ✅ | Pannello live, VU meter LED, fader verticali, browser, player e impostazioni |
| Test di protocollo con mock | 🟡 | Test unitari DSP pronti; mock TCP di protocollo pianificati |

<sub>✅ completato · 🟡 parziale · ⏳ pianificato</sub>

---

## 🧭 Roadmap

```
Fase 1  Fondamenta e setup mise ............ ✅
Fase 2  Streaming Icecast2 e Shoutcast ..... ✅
Fase 3  Mixer audio in tempo reale e MP3 ... ✅
Fase 4  Libreria fuzzy e coda Auto-DJ ...... ✅
Fase 5  Interfaccia Web Rádio Studio (egui)  ✅
Fase 6  Mock di protocollo e pacchetti ..... 🚧  ← siamo qui
```

---

## 🔧 Compilazione

Installa le librerie di sistema audio/encoding su Arch Linux / Omarchy:

```bash
sudo pacman -S --needed pkgconf alsa-lib pipewire-alsa lame
```

Clona il repository e lascia che `mise` installi Rust e avvii l'app:

```bash
git clone https://github.com/pedryvo/radiowebfacility.git
cd radiowebfacility
mise trust
mise install
mise run run
```

Task utili di `mise`:

```bash
mise run check   # cargo fmt --check && cargo clippy --all-targets -- -D warnings
mise run test    # cargo test
mise run build   # target/release/radiowebfacility
```

---

## ⚙️ Configurazione

Impostazioni e profili server sono salvati in:

| | Percorso |
|---|---|
| Configurazione e profili | `~/.config/radiowebfacility/config.toml` |

---

## 📄 Licenza

Distribuito sotto la licenza [GNU General Public License v3.0](LICENSE) (`GPL-3.0-or-later`).
