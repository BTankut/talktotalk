# TalkToTalk

Fully offline AI-powered video dubbing application.

## Features

- **Speech-to-Text**: Whisper-based transcription supporting 20+ languages
- **Translation**: NLLB-powered translation supporting 200+ languages
- **Voice Cloning**: XTTS-based voice synthesis that preserves speaker characteristics
- **Lip Sync**: Wav2Lip-powered lip synchronization
- **Fully Offline**: All processing happens locally - no data leaves your machine

## Requirements

- **OS**: macOS 10.15+, Windows 10+, or Linux
- **RAM**: 8GB minimum, 16GB recommended
- **Storage**: 10GB for models + project space
- **GPU**: Optional but recommended for faster processing
- **FFmpeg**: Required for audio/video processing

## Installation

### From Release

1. Download the latest release for your platform
2. Install the application
3. On first run, download the required AI models (~4.5GB)

### From Source

```bash
# Clone the repository
git clone https://github.com/talktotalk/talktotalk.git
cd talktotalk

# Install dependencies
npm install

# Run in development mode
npm run tauri dev

# Build for production
npm run tauri build
```

## Usage

1. **Create a Project**: Click "New Project" and select a video file
2. **Configure**: Choose source and target languages
3. **Process**: Click "Start Pipeline" to begin processing
4. **Review**: Edit transcriptions and translations as needed
5. **Export**: Export the dubbed video in your preferred format

## Pipeline Stages

1. **Audio Extraction**: Extracts audio track from video
2. **Transcription**: Converts speech to text with timestamps
3. **Translation**: Translates text to target language
4. **Voice Cloning**: Generates speech in cloned voice
5. **Lip Sync**: Synchronizes lip movements with new audio
6. **Compositing**: Merges processed video and audio

## Development

```bash
# Run frontend tests
npm run test

# Run backend tests
npm run test:rust

# Run all tests
npm run test:all
```

## Tech Stack

- **Frontend**: React 18, TypeScript, Tailwind CSS, XState, Zustand
- **Backend**: Rust, Tauri 2.0, SQLite
- **AI Models**: Whisper, NLLB, XTTS, Wav2Lip (ONNX Runtime)

## License

MIT License

## Acknowledgments

- [OpenAI Whisper](https://github.com/openai/whisper)
- [Meta NLLB](https://github.com/facebookresearch/fairseq/tree/nllb)
- [Coqui XTTS](https://github.com/coqui-ai/TTS)
- [Wav2Lip](https://github.com/Rudrabha/Wav2Lip)
- [Tauri](https://tauri.app)
