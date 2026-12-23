# 🎙️ Web Rádio Studio (`radiowebfacility`)

Estúdio de transmissão ao vivo para web rádio escrito em **Rust**, projetado para conectar em estações **Icecast2** (incluindo servidores atrás de **VPN**) e **Shoutcast (v1 e v2)**, com mixer de áudio em tempo real, player integrado, modo automático e buscador instantâneo de acervo.

---

## ✨ Recursos

- **Protocolos de Transmissão**:
  - **Icecast2** (`HTTP PUT` com fallback para `SOURCE`, atualização de metadados `/admin/metadata` e leitura de ouvintes via `/status-json.xsl`).
  - **Shoutcast v1 (ICY)** (handshake clássico na `porta + 1`, `/admin.cgi` e `/7.html`).
  - **Shoutcast v2 (DNAS / Ultravox 2.1)** (framing binário `0x5A` com suporte a `sid`, metadados XML e `/stats?json=1`).
- **Resiliência para VPN**:
  - Buffer de envio desacoplado do áudio em tempo real, *TCP Keepalive* e reconexão automática com *backoff* exponencial.
  - Entrada e saída limpa em mountpoints com `fallback-override=1` (ex.: entra em `/live` assumindo os ouvintes do Auto-DJ `/radio` e devolve ao encerrar).
- **Mixer de Áudio em Tempo Real**:
  - Canal **VOZ** (captura de microfone via `cpal`/PipeWire/ALSA) + Canal **MÚSICA** (decodificação via `symphonia` + resampling `rubato` para 44.1 kHz Stereo).
  - Faders em dB/%, botão `MUTE`, VU meters em LED (Peak/RMS), limiter no `MASTER` e encoding **MP3** (`libmp3lame`).
- **Navegador de Arquivos & Fuzzy Finder (`Ctrl + P`)**:
  - Indexação local de MP3, FLAC, WAV, OGG e M4A com duração e tags ID3 (`lofty`), busca fuzzy instantânea (`nucleo-matcher`) e navegação por pastas.
- **Player & Fila de Reprodução (`AUTO`)**:
  - Controles de transporte, *Shuffle*, *Repeat*, reordenação da fila e **Modo Automático** com envio automático de *Now Playing* para o servidor.

---

## 🛠️ Pré-requisitos e Instalação com `mise`

Este projeto usa o [`mise`](https://mise.jdx.dev/) para gerenciar o toolchain **Rust** e as tarefas de build/teste.

### 1. Dependências de Sistema (Arch Linux / Omarchy)
```bash
sudo pacman -S --needed pkgconf alsa-lib pipewire-alsa lame
```

### 2. Instalar Rust e ferramentas via `mise`
```bash
mise trust
mise install
```

### 3. Executar
```bash
mise run run
```

Outras tarefas disponíveis no `mise.toml`:
- `mise run check` — verifica `cargo fmt` e `cargo clippy`
- `mise run test` — executa os testes unitários
- `mise run build` — gera o binário otimizado em `target/release/radiowebfacility`

---

## ⚙️ Configuração

O arquivo de configuração é salvo automaticamente em:
```text
~/.config/radiowebfacility/config.toml
```

Você pode gerenciar múltiplos perfis (Icecast2 na VPN, Shoutcast v1, Shoutcast v2), escolher o dispositivo de microfone, definir a pasta raiz da biblioteca musical e ajustar o bitrate MP3 (128 / 192 / 320 kbps) diretamente pela interface gráfica em **Configurações**.

---

## 🧱 Arquitetura

```text
src/
├── main.rs              # Ponto de entrada e runtime Tokio + eframe
├── app.rs               # Estado da aplicação e coordenação UI <-> Engine
├── config/              # Perfis de servidor, áudio e persistência TOML
├── stream/              # Trait StreamTarget: Icecast2, Shoutcast v1/v2 e reconexão VPN
├── audio/               # Captura (cpal), Decoder (symphonia/rubato), Mixer DSP e LAME MP3
├── library/             # Indexador (lofty), Fuzzy Finder (nucleo) e Fila/Auto-DJ
└── ui/                  # Interface gráfica em egui (Mixer, Live, Browser, Player)
```

---

## 📄 Licença

Distribuído sob a licença MIT.
