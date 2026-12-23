<div align="center">

<img src="docs/assets/logo.svg" alt="Web Rádio Studio — Console de Diffusion en Direct" width="160">

# radiowebfacility

**Studio moderne de diffusion en direct en Rust pour Icecast2 (résilient VPN) & Shoutcast v1/v2**

[![Rust](https://img.shields.io/badge/rust-2024_edition-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/statut-en_développement-blue)](#-avancement)
[![Tooling](https://img.shields.io/badge/géré_avec-mise-7c3aed)](https://mise.jdx.dev/)
[![Platforms](https://img.shields.io/badge/plateformes-Linux_(PipeWire_%2F_ALSA)-lightgrey)](#-compilation)
[![License: GPL-3.0](https://img.shields.io/badge/licence-GPL--3.0--or--later-blue)](LICENSE)

_Passez en direct sur VPN en un clic — mixeur DSP temps réel, encodeur MP3,<br>bibliothèque fuzzy instantanée et transition fluide avec l'Auto-DJ._

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Deutsch](README.de.md) · **Français** · [中文](README.zh-CN.md) · [Русский](README.ru.md)

</div>

---

<div align="center">
  <img src="docs/assets/screenshot.png" alt="Web Rádio Studio v1.0.0" width="820">
</div>

## 🎙️ À propos

**radiowebfacility** (*Web Rádio Studio*) est une console de diffusion de bureau légère et native écrite en **Rust** pour les webradios utilisant **Icecast2** (y compris derrière un **VPN**) et **Shoutcast (v1 & v2)**.

- 🌐 **Streaming multiprotocole** : **Icecast2** natif (`HTTP PUT` avec repli `SOURCE`, `/admin/metadata`, `/status-json.xsl`), **Shoutcast v1** (ICY `port + 1`, `/admin.cgi`, `/7.html`) et **Shoutcast v2** (trames binaires Ultravox `0x5A` + `/stats?json=1`).
- 🔒 **Conçu pour le VPN** : Tampon réseau découplé de l'audio temps réel, *TCP Keepalive* (`socket2`) et reconnexion automatique avec *backoff* exponentiel pour que les micro-coupures du tunnel ne figent pas l'audio.
- 🎚️ **Mixeur DSP temps réel** : Pipeline *lock-free* (`rtrb`) avec canaux **VOZ** (microphone via `cpal`/PipeWire/ALSA) et **MÚSICA**, faders en dB/%, boutons `MUTE`, VU-mètres LED à 24 segments, limiteur doux sur **MASTER** et encodage **MP3** (`libmp3lame`, 96–320 kbps).
- ⚡ **Recherche fuzzy instantanée (`Ctrl + P`)** : Indexation asynchrone (`walkdir` + tags ID3/Vorbis via `lofty`) associée à `nucleo-matcher` pour rechercher en quelques millisecondes parmi des milliers de titres.
- 🤖 **Auto-DJ et bascule fluide** : File d'attente avec mode `AUTO`, aléatoire/répétition et mise à jour automatique des métadonnées *Now Playing* — idéal pour prendre le relais sur `/live` (`fallback-override=1`) et rendre les auditeurs à `/radio` en fin d'émission.

> [!TIP]
> Tout — y compris la chaîne d'outils Rust — est géré de manière déclarative via [`mise.toml`](mise.toml). Aucune configuration manuelle de `rustup` requise.

---

## 📊 Avancement

| Domaine | Statut | Détails |
|---|:---:|---|
| Chaîne `mise` & workspace | ✅ | Rust `stable`, tâches (`check`, `test`, `build`, `run`) dans [`mise.toml`](mise.toml) |
| Profils serveur & config | ✅ | Persistance TOML multi-profils (`Icecast2`, `ShoutcastV1`, `ShoutcastV2`) |
| Client **Icecast2** | ✅ | `PUT` / `SOURCE`, métadonnées, compteur d'auditeurs et keepalive VPN |
| Clients **Shoutcast v1 & v2** | ✅ | ICY (`port + 1`) et Ultravox 2.1 (`0x5A`) + statistiques |
| Mixeur DSP & encodeur MP3 | ✅ | `cpal` capture/moniteur, `symphonia` + `rubato` 44.1 kHz, `mp3lame-encoder` |
| Bibliothèque fuzzy & file `AUTO` | ✅ | Tags `lofty`, `nucleo-matcher` (`Ctrl + P`), aléatoire/répétition |
| Interface bureau (`egui`) | ✅ | Panneau live, VU-mètres LED, faders verticaux, navigateur, lecteur et réglages |
| Tests de protocole (mock) | 🟡 | Tests unitaires DSP prêts ; mocks TCP de protocoles prévus |

<sub>✅ terminé · 🟡 partiel · ⏳ prévu</sub>

---

## 🧭 Feuille de route

```
Phase 1  Fondations & setup mise ........... ✅
Phase 2  Streaming Icecast2 & Shoutcast .... ✅
Phase 3  Mixeur audio temps réel & MP3 ..... ✅
Phase 4  Bibliothèque fuzzy & file Auto-DJ . ✅
Phase 5  Interface Web Rádio Studio (egui) . ✅
Phase 6  Mocks protocole & empaquetage ..... 🚧  ← nous sommes ici
```

---

## 🔧 Compilation

Installez les bibliothèques système audio/encodage sous Arch Linux / Omarchy :

```bash
sudo pacman -S --needed pkgconf alsa-lib pipewire-alsa lame
```

Clonez le dépôt et laissez `mise` installer Rust et lancer l'application :

```bash
git clone https://github.com/pedryvo/radiowebfacility.git
cd radiowebfacility
mise trust
mise install
mise run run
```

Tâches `mise` utiles :

```bash
mise run check   # cargo fmt --check && cargo clippy --all-targets -- -D warnings
mise run test    # cargo test
mise run build   # target/release/radiowebfacility
```

---

## ⚙️ Configuration

Les paramètres et profils sont enregistrés dans :

| | Chemin |
|---|---|
| Configuration & profils | `~/.config/radiowebfacility/config.toml` |

---

## 📄 Licence

Distribué sous licence [GNU General Public License v3.0](LICENSE) (`GPL-3.0-or-later`).
