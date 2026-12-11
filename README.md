# EasySound Pro — Console de Áudio Digital & Mixer Virtual

Console de mixagem e controle avançado de áudio em tempo real inspirado no **Voicemeeter Potato**, construído com **Tauri v2**, **Rust DSP (48 kHz)**, **RNNoise AI** e **React + TypeScript + Tailwind CSS v4**.

Compatível com **Linux (AppImage, `.deb`, `.rpm` e Arch/Manjaro `PKGBUILD`)**, **Windows (`.exe` NSIS / `.msi` via WASAPI)** e **macOS (`.dmg` Universal via CoreAudio)**, pronto para uso profissional com **OBS Studio**, Discord, podcasts e produção de áudio.

---

## Recursos Principais

### Tudo do Voicemeeter Potato + Exclusivos EasySound Pro
- **5 Entradas Físicas (`IN 1` – `IN 5`)** com seleção de microfones/interfaces, **Supressor de Ruído Neural RNNoise AI (`nnnoiseless`)** em tempo real (mesmo motor do OBS Studio), **Intellipan 2D X/Y** (*Cor*, *Modulação*, *Posição*), **Compressor** com medidor GR, **Noise Gate**, **Denoiser**, **High-Pass Filter (HPF)**, **Limiter**, **Abertura Estéreo**, **Inversão de Fase (Ø)**, **Pré/Pós-Fader**, envios de **Reverb/Delay**, **Mono**, **Solo** e **Mute**.
- **3 Canais Virtuais (`VAIO`, `AUX`, `VAIO3`)**: no Linux cria sinks reais e limpos no PipeWire (`EasySound VAIO (Saída Principal)`, `EasySound AUX (Saída Comms)`, `EasySound VAIO3 (Saída Música)`) com EQ de 3 bandas, Compressor, **Karaoke / Mute Center** e Auto-Ducking.
- **8 Buses de Saída (`A1`–`A5` Físicos + `B1`–`B3` Microfones Virtuais)**:
  - **A1–A5**: até 5 saídas físicas simultâneas com seletor largo e legível.
  - **B1–B3**: no Linux cria microfones virtuais puros via `module-pipe-source` (`EasySound Mic B1 (Voz / Microfone)`, `EasySound Mic B2 (OBS Studio Mix)`, `EasySound Mic B3 (Gravação / Extra)`) sem poluir a lista de Saída do sistema.
  - **15-Band ISO Graphic EQ** por bus com curva SVG interativa + **10 Bus Modes** + **Sends-on-Fader (`MIX`)**.
- **Saída MASTER Dedicada**: Fader Master, Medidor VU Estéreo + Pico dBFS, Balance, **DIM (-20 dB)**, **MONO**, **Limiter**, **MUTE MASTER**, **`+ MIC NA SAÍDA`** e **`MASTER → OBS (B2)`**.
- **OBS Studio Ready**: botão **Modo OBS Studio** em 1 clique + **App Router PipeWire ao Vivo**, **Analisador FFT 48 bandas + LUFS**, **Reverb Freeverb**, **Delay Estéreo Ping-Pong**, **Auto-Ducker Sidechain**, **Tape Deck (WAV/MP3/FLAC/OGG)**, **Gravador WAV 32-bit float**, **Macros (`F1`–`F6`)**, **Soundpad Polifônico de 8 Slots**, **Patchbay 8×8** e **System Tray**.

---

## Plataformas & Empacotamento

| Plataforma | Formato | Comando / Origem |
|---|---|---|
| **Linux Universal** | `.AppImage` | `npm run tauri:build` |
| **Debian / Ubuntu / Mint / Pop!_OS** | `.deb` | `npm run tauri:build:deb` |
| **Fedora / openSUSE / RHEL / Nobara** | `.rpm` | `npm run tauri:build:rpm` |
| **Linux Todos de uma vez** | `.AppImage` + `.deb` + `.rpm` | `npm run tauri:build:linux` |
| **Arch Linux / Manjaro / EndeavourOS** | `.pkg.tar.zst` | `packaging/arch/PKGBUILD` (`makepkg -si`) |
| **Windows 10 / 11 (x64)** | `.exe` (NSIS) + `.msi` | `npm run tauri:build:win` |
| **macOS (Apple Silicon + Intel)** | `.dmg` (Universal) | `npm run tauri:build:mac` |

> O workflow automatizado em [`.github/workflows/build-release.yml`](.github/workflows/build-release.yml) compila automaticamente **AppImage, `.deb`, `.rpm`, Arch `.pkg.tar.zst`, Windows `.exe`/`.msi` e macOS `.dmg` Universal** a cada push ou tag `v*`.

### Nota para Windows
No Windows, o EasySound Pro usa áudio nativo **WASAPI (`cpal`)** para todas as entradas/saídas físicas. Para roteamento virtual entre aplicativos (VAIO / OBS Mic virtual) no Windows, basta instalar o driver gratuito **VB-Cable** — o EasySound Pro detecta automaticamente os cabos virtuais instalados.

---

## Desenvolvimento Local

```bash
npm install
npm run tauri:dev
```
