<div align="center">

<img src="docs/assets/logo.svg" alt="Web Rádio Studio — Консоль прямого эфира" width="160">

# radiowebfacility

**Современная студия прямого эфира на Rust для Icecast2 (устойчивая к VPN) и Shoutcast v1/v2**

[![Rust](https://img.shields.io/badge/rust-2024_edition-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/status-в_разработке-blue)](#-прогресс)
[![Tooling](https://img.shields.io/badge/управляется-mise-7c3aed)](https://mise.jdx.dev/)
[![Platforms](https://img.shields.io/badge/платформы-Linux_(PipeWire_%2F_ALSA)-lightgrey)](#-сборка-и-запуск)
[![License: GPL-3.0](https://img.shields.io/badge/лицензия-GPL--3.0--or--later-blue)](LICENSE)

_Выходите в прямой эфир через VPN в один клик — DSP-микшер реального времени,<br>MP3-кодер, мгновенный нечёткий поиск по фонотеке и плавный переход на Auto-DJ._

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [中文](README.zh-CN.md) · **Русский**

</div>

---

<div align="center">
  <img src="docs/assets/screenshot.png" alt="Web Rádio Studio v1.0.0" width="820">
</div>

## 🎙️ О проекте

**radiowebfacility** (*Web Rádio Studio*) — это лёгкая нативная вещательная консоль на **Rust** для интернет-радиостанций на базе **Icecast2** (включая серверы за **VPN**) и **Shoutcast (v1 и v2)**.

- 🌐 **Мультипротокольное вещание**: Нативная поддержка **Icecast2** (`HTTP PUT` с откатом на `SOURCE`, `/admin/metadata`, `/status-json.xsl`), **Shoutcast v1** (ICY `порт + 1`, `/admin.cgi`, `/7.html`) и **Shoutcast v2** (бинарный фрейминг Ultravox `0x5A` + `/stats?json=1`).
- 🔒 **Надёжность в VPN**: Сетевой джиттер-буфер отделён от аудиопотока реального времени, агрессивный TCP Keepalive (`socket2`) и автоматическое переподключение с экспоненциальной задержкой защищают эфир от сбоев туннеля.
- 🎚️ **DSP-микшер реального времени**: Lock-free конвейер (`rtrb`) с каналами **VOZ** (микрофон через `cpal`/PipeWire/ALSA) и **MÚSICA**, фейдерами в дБ/%, кнопками `MUTE`, 24-сегментными LED-индикаторами уровня, мягким лимитером на **MASTER** и кодированием **MP3** (`libmp3lame`, 96–320 kbps).
- ⚡ **Мгновенный поиск по фонотеке (`Ctrl + P`)**: Асинхронное сканирование папок (`walkdir` + теги ID3/Vorbis через `lofty`) и `nucleo-matcher` для поиска среди тысяч треков за миллисекунды.
- 🤖 **Auto-DJ и плавный fallback**: Очередь воспроизведения с режимом `AUTO`, перемешиванием/повтором и автоматическим обновлением метаданных *Now Playing* — идеально для перехвата `/live` (`fallback-override=1`) и возврата слушателей на `/radio` после окончания эфира.

> [!TIP]
> Всё окружение — включая сам компилятор Rust — декларативно управляется через [`mise.toml`](mise.toml). Ручная настройка `rustup` не требуется.

---

## 📊 Прогресс

| Модуль | Статус | Подробности |
|---|:---:|---|
| Окружение `mise` и workspace | ✅ | Rust `stable`, задачи (`check`, `test`, `build`, `run`) в [`mise.toml`](mise.toml) |
| Профили серверов и конфиг | ✅ | Многопрофильный TOML (`Icecast2`, `ShoutcastV1`, `ShoutcastV2`) |
| Клиент **Icecast2** | ✅ | `PUT` / `SOURCE`, метаданные, счётчик слушателей, VPN keepalive |
| Клиенты **Shoutcast v1 и v2** | ✅ | ICY (`порт + 1`) и Ultravox 2.1 (`0x5A`) + статистика |
| DSP-микшер и MP3-кодер | ✅ | `cpal` захват/монитор, `symphonia` + `rubato` 44.1 кГц, `mp3lame-encoder` |
| Фонотека и очередь `AUTO` | ✅ | Теги `lofty`, `nucleo-matcher` (`Ctrl + P`), shuffle/repeat |
| Графический интерфейс (`egui`) | ✅ | Панель эфира, LED VU-метры, фейдеры, браузер, плеер и настройки |
| Mock-тесты протоколов | 🟡 | Модульные тесты DSP готовы; TCP mock-тесты в планах |

<sub>✅ готово · 🟡 частично · ⏳ запланировано</sub>

---

## 🧭 Дорожная карта

```
Этап 1  Основа и настройка mise ............ ✅
Этап 2  Вещание Icecast2 и Shoutcast ....... ✅
Этап 3  Аудиомикшер и MP3-кодер ............ ✅
Этап 4  Нечёткий поиск и очередь Auto-DJ ... ✅
Этап 5  Интерфейс Web Rádio Studio (egui) .. ✅
Этап 6  Mock-тесты и упаковка .............. 🚧  ← мы здесь
```

---

## 🔧 Сборка и запуск

Установите системные библиотеки звука и кодирования в Arch Linux / Omarchy:

```bash
sudo pacman -S --needed pkgconf alsa-lib pipewire-alsa lame
```

Клонируйте репозиторий и позвольте `mise` установить Rust и запустить приложение:

```bash
git clone https://github.com/pedryvo/radiowebfacility.git
cd radiowebfacility
mise trust
mise install
mise run run
```

Полезные команды `mise`:

```bash
mise run check   # cargo fmt --check && cargo clippy --all-targets -- -D warnings
mise run test    # cargo test
mise run build   # target/release/radiowebfacility
```

---

## ⚙️ Конфигурация

Настройки и профили серверов хранятся в:

| | Путь |
|---|---|
| Конфигурация и профили | `~/.config/radiowebfacility/config.toml` |

---

## 📄 Лицензия

Распространяется под лицензией [GNU General Public License v3.0](LICENSE) (`GPL-3.0-or-later`).
