<div align="center">

# TalkToTalk

**Fully Offline AI-Powered Video Dubbing Application**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Tauri](https://img.shields.io/badge/Tauri-2.0-FFC131?logo=tauri&logoColor=white)](https://tauri.app)
[![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=white)](https://react.dev)
[![Rust](https://img.shields.io/badge/Rust-1.75+-DEA584?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![TypeScript](https://img.shields.io/badge/TypeScript-5.0-3178C6?logo=typescript&logoColor=white)](https://www.typescriptlang.org)

[Features](#features) | [Installation](#installation) | [Usage](#usage) | [Development](#development) | [Contributing](#contributing)

---

<img src="docs/screenshot.png" alt="TalkToTalk Screenshot" width="800" />

*Transform videos into any language while preserving the original speaker's voice*

</div>

## Overview

TalkToTalk is a desktop application that enables seamless video dubbing using state-of-the-art AI models. All processing happens locally on your machine - no internet connection required, no data leaves your device.

### Why TalkToTalk?

- **Complete Privacy**: Your videos never leave your computer
- **No Subscriptions**: One-time download, unlimited use
- **Professional Quality**: Industry-leading AI models for natural results
- **Cross-Platform**: Works on macOS, Windows, and Linux

## Features

| Feature | Description |
|---------|-------------|
| **Speech-to-Text** | Whisper-based transcription supporting 20+ languages with word-level timestamps |
| **Translation** | NLLB-powered neural machine translation for 200+ language pairs |
| **Voice Cloning** | XTTS-based voice synthesis that preserves speaker characteristics and emotions |
| **Lip Sync** | Wav2Lip-powered lip synchronization for natural-looking results |
| **Segment Editor** | Fine-tune transcriptions and translations before processing |
| **Batch Processing** | Process multiple videos in sequence |
| **Export Options** | Multiple output formats and quality settings |

## System Requirements

| Component | Minimum | Recommended |
|-----------|---------|-------------|
| **OS** | macOS 10.15+ / Windows 10+ / Linux | macOS 12+ / Windows 11 |
| **CPU** | 4 cores | 8+ cores (Apple Silicon / AMD Ryzen) |
| **RAM** | 8 GB | 16 GB+ |
| **Storage** | 15 GB | 30 GB+ (for models + projects) |
| **GPU** | - | Metal / CUDA compatible (optional) |

### Dependencies

> **⚠️ Important:** TalkToTalk strictly requires FFmpeg to be installed and available in your system PATH to process audio and video. The application will not function without it.

- **FFmpeg**: Required for audio/video processing
  ```bash
  # macOS
  brew install ffmpeg

  # Ubuntu/Debian
  sudo apt install ffmpeg

  # Windows (with Chocolatey)
  choco install ffmpeg
  ```

## Installation

### Download Release

1. Visit the [Releases](https://github.com/talktotalk/talktotalk/releases) page
2. Download the installer for your platform:
   - macOS: `TalkToTalk_x.x.x_universal.dmg`
   - Windows: `TalkToTalk_x.x.x_x64-setup.exe`
   - Linux: `TalkToTalk_x.x.x_amd64.AppImage`
3. Install and launch the application
4. On first run, download the required AI models (~4.5 GB)

### Build from Source

```bash
# Clone the repository
git clone https://github.com/talktotalk/talktotalk.git
cd talktotalk

# Install Node.js dependencies
npm install

# Run in development mode
npm run tauri dev

# Build for production
npm run tauri build
```

## Usage

### Quick Start

1. **Create Project** - Click "New Project" and select a video file
2. **Configure** - Choose your target language (source is auto-detected)
3. **Process** - Click "Start Pipeline" and wait for processing
4. **Review** - Edit segments if needed for perfect results
5. **Export** - Save your dubbed video

### Pipeline Stages

```
┌──────────────┐    ┌───────────────┐    ┌─────────────┐
│    Video     │───>│    Audio      │───>│  Whisper    │
│    Input     │    │  Extraction   │    │  STT        │
└──────────────┘    └───────────────┘    └──────┬──────┘
                                                │
┌──────────────┐    ┌───────────────┐    ┌──────▼──────┐
│    Final     │<───│   Wav2Lip     │<───│    NLLB     │
│    Video     │    │   Lip Sync    │    │  Translate  │
└──────────────┘    └───────┬───────┘    └──────┬──────┘
                            │                   │
                    ┌───────▼───────┐    ┌──────▼──────┐
                    │  Composite    │<───│    XTTS     │
                    │    Video      │    │  Voice Clone│
                    └───────────────┘    └─────────────┘
```

### Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `N` | New Project |
| `Space` | Play/Pause Preview |
| `Cmd/Ctrl + S` | Save Project |
| `Cmd/Ctrl + E` | Export Video |
| `Esc` | Close Modal |

## Development

### Project Structure

```
talktotalk/
├── src/                    # React frontend
│   ├── components/         # UI components
│   ├── stores/             # Zustand state stores
│   ├── hooks/              # Custom React hooks
│   └── types/              # TypeScript definitions
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── commands/       # Tauri commands
│   │   ├── pipeline/       # AI processing pipeline
│   │   ├── models/         # Model management
│   │   └── database/       # SQLite operations
│   └── Cargo.toml
├── package.json
└── tauri.conf.json
```

### Tech Stack

**Frontend**
- React 19 with TypeScript
- Tailwind CSS v4
- Zustand (state management)
- XState (pipeline state machine)

**Backend**
- Rust with Tauri 2.0
- SQLite (project storage)
- ONNX Runtime (AI inference)

**AI Models**
- [Whisper](https://github.com/openai/whisper) - Speech recognition
- [NLLB](https://github.com/facebookresearch/fairseq/tree/nllb) - Translation
- [XTTS](https://github.com/coqui-ai/TTS) - Voice synthesis
- [Wav2Lip](https://github.com/Rudrabha/Wav2Lip) - Lip synchronization

### Running Tests

```bash
# Frontend tests
npm run test

# Rust backend tests
cd src-tauri && cargo test

# All tests
npm run test:all
```

### CLI Mode

TalkToTalk also includes a CLI for automation and scripting:

```bash
# Create a project
cargo run --bin talktotalk-cli -- project create --name "My Dub" --video input.mp4 --target-lang es

# Run full pipeline
cargo run --bin talktotalk-cli -- pipeline run <project_id>

# Prefer offline engines + male voice profile
cargo run --bin talktotalk-cli -- pipeline run <project_id> --offline --voice-profile male

# Skip finished stages (re-clone + export only)
cargo run --bin talktotalk-cli -- pipeline run <project_id> --skip transcribe,translate,sync

# List models (placeholder until full model manager wires in)
cargo run --bin talktotalk-cli -- model list
```

CLI voice/engine controls:
- `--voice-profile male|female` or env `TALKTOTALK_VOICE_PROFILE`.
- `--offline` or `TALKTOTALK_OFFLINE=1` to prefer offline TTS/translation (pyttsx3 + argos-translate). Falls back to online if missing.
- `TALKTOTALK_OFFLINE_TRANSLATION=1` forces offline translation even without the global flag.

---

## Contributing

Contributions are welcome! Please read our [Contributing Guide](CONTRIBUTING.md) before submitting a PR.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'feat: add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## Roadmap

- [ ] Real-time preview during processing
- [ ] Multi-speaker detection and cloning
- [ ] Subtitle export (SRT, VTT)
- [ ] Cloud processing option (optional)
- [ ] Plugin system for custom models
- [ ] Mobile companion app

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- [OpenAI Whisper](https://github.com/openai/whisper) - Speech recognition model
- [Meta NLLB](https://github.com/facebookresearch/fairseq/tree/nllb) - Translation model
- [Coqui XTTS](https://github.com/coqui-ai/TTS) - Voice synthesis
- [Wav2Lip](https://github.com/Rudrabha/Wav2Lip) - Lip synchronization
- [Tauri](https://tauri.app) - Desktop application framework

---

<div align="center">

**[Website](https://talktotalk.app)** | **[Documentation](https://docs.talktotalk.app)** | **[Discord](https://discord.gg/talktotalk)**

Made with love for content creators worldwide

</div>
