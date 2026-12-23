<div align="center">

<img src="docs/assets/logo.svg" alt="Web Rádio Studio — Console de Transmissão" width="160">

# radiowebfacility

**Estúdio de transmissão ao vivo em Rust para Icecast2 (via VPN) e Shoutcast v1/v2**

[![Rust](https://img.shields.io/badge/rust-2024_edition-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/status-em_desenvolvimento-blue)](#-progresso)
[![Tooling](https://img.shields.io/badge/gerenciado_com-mise-7c3aed)](https://mise.jdx.dev/)
[![Platforms](https://img.shields.io/badge/plataformas-Linux_(PipeWire_%2F_ALSA)-lightgrey)](#-compilando)
[![License: GPL-3.0](https://img.shields.io/badge/licença-GPL--3.0--or--later-blue)](LICENSE)

_Entre ao vivo pela VPN em um clique — mixer DSP em tempo real, encoder MP3,<br>buscador fuzzy instantâneo e transição automática com o Auto-DJ._

[English](README.md) · **Português** · [Español](README.es.md) · [Italiano](README.it.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [中文](README.zh-CN.md) · [Русский](README.ru.md)

</div>

---

<div align="center">
  <img src="docs/assets/screenshot.png" alt="Web Rádio Studio v1.0.0" width="820">
</div>

## 🎙️ Sobre

**radiowebfacility** (*Web Rádio Studio*) é um console desktop leve e nativo escrito em **Rust** para estações de web rádio que operam com **Icecast2** (incluindo servidores atrás de **VPN**) e **Shoutcast (v1 e v2)**.

- 🌐 **Multi-protocolo**: Suporte nativo a **Icecast2** (`HTTP PUT` com fallback `SOURCE`, `/admin/metadata`, `/status-json.xsl`), **Shoutcast v1** (ICY `porta + 1`, `/admin.cgi`, `/7.html`) e **Shoutcast v2** (framing binário Ultravox `0x5A` + `/stats?json=1`).
- 🔒 **Resiliência para VPN**: Buffer de rede desacoplado do áudio em tempo real, *TCP Keepalive* (`socket2`) e reconexão automática com *backoff* exponencial para que oscilações no túnel VPN não travem a transmissão.
- 🎚️ **Mixer DSP em tempo real**: Pipeline lock-free (`rtrb`) com canais **VOZ** (microfone via `cpal`/PipeWire/ALSA) e **MÚSICA**, faders em dB/%, botão `MUTE`, VU meters de 24 segmentos em LED, limiter no **MASTER** e encoding **MP3** (`libmp3lame`, 96–320 kbps).
- ⚡ **Buscador Fuzzy (`Ctrl + P`)**: Indexação local (`walkdir` + tags ID3/Vorbis via `lofty`) com busca instantânea (`nucleo-matcher`) em bibliotecas com milhares de faixas.
- 🤖 **Modo Automático (`AUTO`)**: Fila de reprodução com *Shuffle*, *Repeat* e envio automático de *Now Playing* — ideal para assumir `/live` (`fallback-override=1`) e devolver os ouvintes ao `/radio` ao encerrar.

> [!TIP]
> Todo o ambiente — incluindo o próprio compilador Rust — é gerenciado pelo [`mise.toml`](mise.toml).

---

## 📊 Progresso

| Área | Status | Detalhes |
|---|:---:|---|
| Toolchain `mise` & workspace | ✅ | Rust `stable`, tasks (`check`, `test`, `build`, `run`) no [`mise.toml`](mise.toml) |
| Perfis de servidor & config | ✅ | Persistência TOML multi-perfil (`Icecast2`, `ShoutcastV1`, `ShoutcastV2`) |
| Cliente **Icecast2** | ✅ | `PUT` / `SOURCE`, metadados, leitura de ouvintes e keepalive VPN |
| Clientes **Shoutcast v1 & v2** | ✅ | ICY (`porta + 1`) e Ultravox 2.1 (`0x5A`) + leitura de ouvintes |
| Mixer DSP & encoder MP3 | ✅ | `cpal` captura/monitor, `symphonia` + `rubato` 44.1 kHz, `mp3lame-encoder` |
| Biblioteca Fuzzy & fila `AUTO` | ✅ | Tags `lofty`, busca `nucleo-matcher` (`Ctrl + P`), shuffle/repeat |
| Interface gráfica (`egui`) | ✅ | Painel Live, VU meters LED, faders verticais, navegador, player e config |
| Testes de protocolo com mock | ✅ | Testes unitários de DSP + servidores TCP mock para Icecast2 e Shoutcast v1/v2 |

<sub>✅ pronto · 🟡 parcial · ⏳ planejado</sub>

---

## 🔧 Compilando

Instale as dependências de áudio/encoding no Arch Linux / Omarchy:

```bash
sudo pacman -S --needed pkgconf alsa-lib pipewire-alsa lame
```

Clone o repositório e deixe o `mise` instalar o Rust e rodar o programa:

```bash
git clone https://github.com/pedryvo/radiowebfacility.git
cd radiowebfacility
mise trust
mise install
mise run run
```

---

## 📄 Licença

Distribuído sob a licença [GNU General Public License v3.0](LICENSE) (`GPL-3.0-or-later`).
