<div align="center">

<img src="docs/assets/logo.svg" alt="Web Rádio Studio — Consola de Transmisión en Vivo" width="160">

# radiowebfacility

**Estudio moderno de transmisión en vivo en Rust para Icecast2 (resiliente a VPN) y Shoutcast v1/v2**

[![Rust](https://img.shields.io/badge/rust-2024_edition-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/status-en_desarrollo-blue)](#-progreso)
[![Tooling](https://img.shields.io/badge/gestionado_con-mise-7c3aed)](https://mise.jdx.dev/)
[![Platforms](https://img.shields.io/badge/plataformas-Linux_(PipeWire_%2F_ALSA)-lightgrey)](#-compilación)
[![License: GPL-3.0](https://img.shields.io/badge/licencia-GPL--3.0--or--later-blue)](LICENSE)

_Sal en vivo por VPN en un clic — mezclador DSP en tiempo real, codificador MP3,<br>biblioteca con búsqueda difusa instantánea y transición fluida con Auto-DJ._

[English](README.md) · [Português](README.pt-BR.md) · **Español** · [Italiano](README.it.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [中文](README.zh-CN.md) · [Русский](README.ru.md)

</div>

---

<div align="center">
  <img src="docs/assets/screenshot.png" alt="Web Rádio Studio v1.0.0" width="820">
</div>

## 🎙️ Acerca de

**radiowebfacility** (*Web Rádio Studio*) es una consola de transmisión de escritorio ligera y nativa escrita en **Rust** para estaciones de radio por internet que usan **Icecast2** (incluidos servidores detrás de una **VPN**) y **Shoutcast (v1 y v2)**.

- 🌐 **Streaming multiprotocolo**: **Icecast2** nativo (`HTTP PUT` con respaldo `SOURCE`, `/admin/metadata`, `/status-json.xsl`), **Shoutcast v1** (ICY `puerto + 1`, `/admin.cgi`, `/7.html`) y **Shoutcast v2** (tramas binarias Ultravox `0x5A` + `/stats?json=1`).
- 🔒 **Diseñado para VPN**: Búfer de red desacoplado del audio en tiempo real, *TCP Keepalive* (`socket2`) y reconexión automática con *backoff* exponencial para que los cortes del túnel no congelen el motor de audio.
- 🎚️ **Mezclador DSP en tiempo real**: Pipeline *lock-free* (`rtrb`) con canales **VOZ** (micrófono vía `cpal`/PipeWire/ALSA) y **MÚSICA**, faders en dB/%, botones `MUTE`, vúmetros LED de 24 segmentos, limitador suave en **MASTER** y codificación **MP3** (`libmp3lame`, 96–320 kbps).
- ⚡ **Biblioteca difusa instantánea (`Ctrl + P`)**: Escáner asíncrono de carpetas (`walkdir` + etiquetas ID3/Vorbis con `lofty`) junto a `nucleo-matcher` para buscar en milisegundos entre miles de pistas.
- 🤖 **Auto-DJ y respaldo fluido**: Gestión de cola con modo `AUTO`, aleatorio/repetición y actualización automática de metadatos *Now Playing* — ideal para tomar `/live` (`fallback-override=1`) y devolver los oyentes a `/radio` al finalizar.

> [!TIP]
> Todo —incluido el compilador de Rust— se gestiona de forma declarativa mediante [`mise.toml`](mise.toml). No hace falta configurar `rustup` manualmente.

---

## 📊 Progreso

| Área | Estado | Detalles |
|---|:---:|---|
| Toolchain `mise` y workspace | ✅ | Rust `stable`, tareas (`check`, `test`, `build`, `run`) en [`mise.toml`](mise.toml) |
| Perfiles de servidor y config | ✅ | Persistencia TOML multiperfil (`Icecast2`, `ShoutcastV1`, `ShoutcastV2`) |
| Cliente **Icecast2** | ✅ | `PUT` / `SOURCE`, metadatos, conteo de oyentes y keepalive VPN |
| Clientes **Shoutcast v1 y v2** | ✅ | ICY (`puerto + 1`) y Ultravox 2.1 (`0x5A`) + estadísticas |
| Mezclador DSP y MP3 | ✅ | `cpal` captura/monitor, `symphonia` + `rubato` 44.1 kHz, `mp3lame-encoder` |
| Biblioteca difusa y cola `AUTO` | ✅ | Etiquetas `lofty`, `nucleo-matcher` (`Ctrl + P`), aleatorio/repetición |
| Interfaz de escritorio (`egui`) | ✅ | Panel en vivo, vúmetros LED, faders verticales, navegador, reproductor y ajustes |
| Pruebas de protocolo con mock | 🟡 | Pruebas unitarias de DSP listas; mocks TCP de protocolos planificados |

<sub>✅ listo · 🟡 parcial · ⏳ planificado</sub>

---

## 🧭 Hoja de Ruta

```
Fase 1  Base y configuración con mise ...... ✅
Fase 2  Streaming Icecast2 y Shoutcast ..... ✅
Fase 3  Mezclador en tiempo real y MP3 ..... ✅
Fase 4  Biblioteca difusa y cola Auto-DJ ... ✅
Fase 5  Interfaz Web Rádio Studio (egui) ... ✅
Fase 6  Mocks de protocolo y empaquetado ... 🚧  ← estamos aquí
```

---

## 🔧 Compilación

Instala las bibliotecas de audio y codificación en Arch Linux / Omarchy:

```bash
sudo pacman -S --needed pkgconf alsa-lib pipewire-alsa lame
```

Clona el repositorio y deja que `mise` instale Rust y ejecute la aplicación:

```bash
git clone https://github.com/pedryvo/radiowebfacility.git
cd radiowebfacility
mise trust
mise install
mise run run
```

Tareas útiles de `mise`:

```bash
mise run check   # cargo fmt --check && cargo clippy --all-targets -- -D warnings
mise run test    # cargo test
mise run build   # target/release/radiowebfacility
```

---

## ⚙️ Configuración

Los ajustes y perfiles se guardan en:

| | Ruta |
|---|---|
| Configuración y perfiles | `~/.config/radiowebfacility/config.toml` |

---

## 📄 Licencia

Distribuido bajo la licencia [GNU General Public License v3.0](LICENSE) (`GPL-3.0-or-later`).
