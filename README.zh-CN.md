<div align="center">

<img src="docs/assets/logo.svg" alt="Web Rádio Studio — 直播推流控制台" width="160">

# radiowebfacility

**基于 Rust 构建的现代网络电台直播推流工作站，支持 Icecast2（VPN 高可用）与 Shoutcast v1/v2**

[![Rust](https://img.shields.io/badge/rust-2024_edition-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/status-开发中-blue)](#-开发进度)
[![Tooling](https://img.shields.io/badge/managed_by-mise-7c3aed)](https://mise.jdx.dev/)
[![Platforms](https://img.shields.io/badge/platforms-Linux_(PipeWire_%2F_ALSA)-lightgrey)](#-构建与运行)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)

_一键通过 VPN 开启直播 — 实时 DSP 调音台、MP3 编码器、<br>毫秒级模糊曲库检索与 Auto-DJ 无缝切换。_

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · **中文** · [Русский](README.ru.md)

</div>

---

<div align="center">
  <img src="docs/assets/screenshot.png" alt="Web Rádio Studio v1.0.0" width="820">
</div>

## 🎙️ 项目简介

**radiowebfacility**（*Web Rádio Studio*）是一款使用 **Rust** 编写的轻量级原生桌面广播控制台，专为部署在 **Icecast2**（支持 **VPN** 内网穿透环境）及 **Shoutcast (v1 / v2)** 上的网络电台而设计。

- 🌐 **多协议推流**：原生支持 **Icecast2**（`HTTP PUT` 及 `SOURCE` 回退、`/admin/metadata`、`/status-json.xsl`）、**Shoutcast v1**（ICY `端口 + 1`、`/admin.cgi`、`/7.html`）与 **Shoutcast v2**（Ultravox `0x5A` 二进制帧封装 + `/stats?json=1`）。
- 🔒 **专为 VPN 优化**：网络抖动缓冲与实时音频线程完全解耦，结合 `socket2` TCP Keepalive 与指数退避自动重连，确保 VPN 隧道波动不会卡死本地音频。
- 🎚️ **实时 DSP 调音台**：基于 `rtrb` 无锁环形缓冲区，提供 **VOZ**（麦克风 `cpal`/PipeWire/ALSA 采集）与 **MÚSICA** 双通道、dB/% 推子、`MUTE` 静音开关、24 段 LED 电平表、**MASTER** 软限幅器及 **MP3** 编码（`libmp3lame`，96–320 kbps）。
- ⚡ **毫秒级模糊曲库（`Ctrl + P`）**：异步扫描本地目录（`walkdir` + `lofty` 读取 ID3/Vorbis 标签），配合 `nucleo-matcher` 在数千首曲目中瞬时检索。
- 🤖 **Auto-DJ 与无缝切流**：播放队列支持 `AUTO` 自动连播、随机/循环播放及自动推送 *Now Playing* 元数据 — 完美配合 `/live`（`fallback-override=1`）接管听众，并在下播后自动切回 `/radio`。

> [!TIP]
> 包括 Rust 工具链在内的所有开发环境均通过 [`mise.toml`](mise.toml) 声明式管理，无需手动配置 `rustup`。

---

## 📊 开发进度

| 模块 | 状态 | 说明 |
|---|:---:|---|
| `mise` 工具链与工作区 | ✅ | Rust `stable` 及 `check` / `test` / `build` / `run` 任务（[`mise.toml`](mise.toml)） |
| 服务器配置与多档案管理 | ✅ | TOML 多档案持久化（`Icecast2`、`ShoutcastV1`、`ShoutcastV2`） |
| **Icecast2** 客户端 | ✅ | `PUT` / `SOURCE` 握手、元数据推送、听众数轮询、VPN 保活 |
| **Shoutcast v1 & v2** 客户端 | ✅ | ICY（`端口 + 1`）与 Ultravox 2.1（`0x5A`）+ 状态轮询 |
| 实时 DSP 调音台与 MP3 | ✅ | `cpal` 采集/监听、`symphonia` + `rubato` 44.1 kHz、`mp3lame-encoder` |
| 模糊曲库与 `AUTO` 队列 | ✅ | `lofty` 标签、`nucleo-matcher`（`Ctrl + P`）、随机/循环 |
| 桌面界面（`egui`） | ✅ | 直播状态面板、LED 电平表、垂直推子、文件浏览、播放器与设置弹窗 |
| 协议 Mock 集成测试 | 🟡 | 已完成 DSP 单元测试；TCP Mock 协议测试规划中 |

<sub>✅ 已完成 · 🟡 部分完成 · ⏳ 计划中</sub>

---

## 🧭 路线图

```
Phase 1  基础架构与 mise 环境 .............. ✅
Phase 2  Icecast2 与 Shoutcast 推流 ........ ✅
Phase 3  实时音频调音台与 MP3 编码 ......... ✅
Phase 4  模糊曲库与 Auto-DJ 队列 ........... ✅
Phase 5  Web Rádio Studio 界面 (egui) ...... ✅
Phase 6  协议 Mock 测试与打包发布 .......... 🚧  ← 当前阶段
```

---

## 🔧 构建与运行

在 Arch Linux / Omarchy 上安装系统音频与编码依赖：

```bash
sudo pacman -S --needed pkgconf alsa-lib pipewire-alsa lame
```

克隆仓库并使用 `mise` 自动安装 Rust 并启动应用：

```bash
git clone https://github.com/pedryvo/radiowebfacility.git
cd radiowebfacility
mise trust
mise install
mise run run
```

常用 `mise` 任务：

```bash
mise run check   # cargo fmt --check && cargo clippy --all-targets -- -D warnings
mise run test    # cargo test
mise run build   # target/release/radiowebfacility
```

---

## ⚙️ 配置路径

配置文件与服务器档案保存在：

| | 路径 |
|---|---|
| 配置与服务器档案 | `~/.config/radiowebfacility/config.toml` |

---

## 📄 许可证

本项目基于 [GNU General Public License v3.0](LICENSE)（`GPL-3.0-or-later`）开源。
