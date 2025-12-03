# TalkToTalk - Claude Code Execution Plan

> **This plan will be provided to Claude Code and executed step by step.**
> When each step is completed, move on to the next. A working application will be achieved at the end of the plan.

---

## Project Information

- **Project Name:** TalkToTalk
- **Description:** Fully offline AI dubbing application
- **Technology:** Tauri 2.0 + React 18 + Rust + ONNX Runtime
- **Goal:** Video dubbing (Whisper STT → NLLB Translation → XTTS Voice Clone → Wav2Lip Sync)

---

## PART 1: Project Setup

### Step 1.1: Create Tauri + React Project

```
Create a new Tauri 2.0 project:
- Project name: talktotalk
- Frontend: React 18 + TypeScript + Vite
- Location: /Users/btmacstudio/Projects/talktotalk

Commands:
1. npm create tauri-app@latest talktotalk -- --template react-ts
2. cd talktotalk
3. npm install
4. cargo tauri dev (for testing)
```

### Step 1.2: Install Basic Dependencies

**Frontend dependencies (npm):**
```
npm install zustand xstate @xstate/react @tauri-apps/api
npm install -D tailwindcss postcss autoprefixer
npx tailwindcss init -p
```

**Backend dependencies (Cargo.toml):**
```toml
[dependencies]
tauri = { version = "2.0", features = ["shell-open"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1", features = ["full"] }
ort = { version = "2.0", features = ["load-dynamic"] }
rusqlite = { version = "0.31", features = ["bundled"] }
rkyv = "0.8"
crossbeam = "0.8"
cpal = "0.15"
rubato = "0.14"
tracing = "0.1"
tracing-subscriber = "0.3"
ffmpeg-next = "7.0"
hound = "3.5"
```

---

## PART 2: Database and Storage

### Step 2.1: SQLite Schema Design

Create `src-tauri/src/database/schema.sql` file:

```sql
-- Projects table
CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    source_video_path TEXT NOT NULL,
    source_language TEXT DEFAULT 'auto',
    target_language TEXT NOT NULL,
    status TEXT DEFAULT 'created',
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Segments table (transcription results)
CREATE TABLE IF NOT EXISTS segments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id TEXT NOT NULL,
    start_time REAL NOT NULL,
    end_time REAL NOT NULL,
    original_text TEXT,
    translated_text TEXT,
    speaker_id INTEGER,
    audio_path TEXT,
    FOREIGN KEY (project_id) REFERENCES projects(id)
);

-- Checkpoints table (for recovery)
CREATE TABLE IF NOT EXISTS checkpoints (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id TEXT NOT NULL,
    stage TEXT NOT NULL,
    data BLOB,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (project_id) REFERENCES projects(id)
);

-- Settings table
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT
);
```

### Step 2.2: Database Manager Module

Create `src-tauri/src/database/mod.rs`:

```rust
// Database connection pool and CRUD operations
// Repository pattern for Project, Segment, Checkpoint
```

---

## PART 3: Model Manager (Critical Module)

### Step 3.1: Model Manager Implementation

Create `src-tauri/src/models/manager.rs`:

**Requirements:**
- Singleton pattern (`lazy_static!` or `OnceCell`)
- Single model loading guarantee with `Mutex<Option<OrtSession>>`
- Hardware capability detection (AVX2, GPU VRAM)
- Model load/unload lifecycle
- Memory tracking

**Models to load:**
1. `whisper-medium-int8.onnx` - Speech-to-Text
2. `nllb-200-distilled-int8.onnx` - Translation
3. `xtts-v2-fp16.onnx` - Voice Cloning
4. `wav2lip-fp16.onnx` - Lip Sync

### Step 3.2: ONNX Model Downloader

System that downloads models on first run:
- UI update with progress callback
- Checksum verification
- Resume support

---

## PART 4: Pipeline Orchestrator (XState)

### Step 4.1: Pipeline State Machine

Create `src/machines/pipelineMachine.ts`:

```typescript
import { createMachine } from 'xstate';

export const pipelineMachine = createMachine({
  id: 'dubbing-pipeline',
  initial: 'idle',
  context: {
    projectId: null,
    progress: 0,
    currentSegment: 0,
    totalSegments: 0,
    error: null,
  },
  states: {
    idle: {
      on: { START: 'extracting' }
    },
    extracting: {
      // Extract audio from video
      on: {
        EXTRACT_COMPLETE: 'transcribing',
        ERROR: 'error'
      }
    },
    transcribing: {
      // STT with Whisper
      on: {
        TRANSCRIBE_COMPLETE: 'translating',
        ERROR: 'error'
      }
    },
    translating: {
      // Translation with NLLB
      on: {
        TRANSLATE_COMPLETE: 'cloning',
        ERROR: 'error'
      }
    },
    cloning: {
      // Voice cloning with XTTS
      on: {
        CLONE_COMPLETE: 'syncing',
        ERROR: 'error'
      }
    },
    syncing: {
      // Lip sync with Wav2Lip
      on: {
        SYNC_COMPLETE: 'compositing',
        ERROR: 'error'
      }
    },
    compositing: {
      // Final video render
      on: {
        COMPOSITE_COMPLETE: 'complete',
        ERROR: 'error'
      }
    },
    complete: {
      type: 'final'
    },
    error: {
      on: { RETRY: 'idle', RESUME: 'resuming' }
    },
    resuming: {
      // Resume from checkpoint
    }
  }
});
```

---

## PART 5: Audio Engine

### Step 5.1: Audio Extraction

`src-tauri/src/audio/extractor.rs`:
- Extract audio from video with FFmpeg
- Convert to WAV format (16kHz, mono)
- Waveform data generation

### Step 5.2: Audio Processing

`src-tauri/src/audio/processor.rs`:
- Speaker diarization
- Segment splitting
- Audio mixing (background + dubbed voice)

---

## PART 6: Frontend UI

### Step 6.1: UI Design (USE frontend-design plugin)

> **IMPORTANT:** The `frontend-design` plugin must be used for this step.
> Plugin command: Call "frontend-design:frontend-design" with Skill tool

**Main Pages:**

1. **Home/Projects Page**
   - Project list (grid view)
   - Create new project button
   - Recent projects
   - Minimal, dark theme

2. **Project Workspace**
   - Left: Video preview + waveform
   - Center: Segment list (original + translated)
   - Right: Settings panel
   - Bottom: Timeline + progress bar

3. **Settings Page**
   - Model management (download/delete)
   - Language preferences
   - Hardware settings (GPU/CPU)
   - Export settings

**Design Requirements:**
- Dark theme (slate-900 background)
- Accent color: Cyan (#06b6d4)
- Glassmorphism effects
- Smooth animations
- Professional, desktop-app feel
- Responsive (min 1024px width)

### Step 6.2: Component Structure

```
src/
├── components/
│   ├── layout/
│   │   ├── Sidebar.tsx
│   │   ├── Header.tsx
│   │   └── MainContent.tsx
│   ├── project/
│   │   ├── ProjectCard.tsx
│   │   ├── ProjectList.tsx
│   │   └── NewProjectModal.tsx
│   ├── workspace/
│   │   ├── VideoPreview.tsx
│   │   ├── Waveform.tsx
│   │   ├── SegmentList.tsx
│   │   ├── SegmentEditor.tsx
│   │   └── Timeline.tsx
│   ├── pipeline/
│   │   ├── PipelineProgress.tsx
│   │   ├── StageIndicator.tsx
│   │   └── ProcessingOverlay.tsx
│   └── ui/
│       ├── Button.tsx
│       ├── Input.tsx
│       ├── Modal.tsx
│       ├── Progress.tsx
│       └── Toast.tsx
├── stores/
│   ├── projectStore.ts
│   ├── pipelineStore.ts
│   └── settingsStore.ts
├── machines/
│   └── pipelineMachine.ts
└── hooks/
    ├── useProject.ts
    ├── usePipeline.ts
    └── useTauri.ts
```

---

## PART 7: Tauri Commands (IPC)

### Step 7.1: Command Definitions

`src-tauri/src/commands/mod.rs`:

```rust
// Project commands
#[tauri::command]
async fn create_project(name: String, video_path: String, target_lang: String) -> Result<Project, String>;

#[tauri::command]
async fn get_projects() -> Result<Vec<Project>, String>;

#[tauri::command]
async fn delete_project(id: String) -> Result<(), String>;

// Pipeline commands
#[tauri::command]
async fn start_pipeline(project_id: String) -> Result<(), String>;

#[tauri::command]
async fn pause_pipeline() -> Result<(), String>;

#[tauri::command]
async fn resume_pipeline() -> Result<(), String>;

// Model commands
#[tauri::command]
async fn get_model_status() -> Result<ModelStatus, String>;

#[tauri::command]
async fn download_model(model_type: String) -> Result<(), String>;

// Audio commands
#[tauri::command]
async fn get_waveform(project_id: String) -> Result<Vec<f32>, String>;

// Export commands
#[tauri::command]
async fn export_video(project_id: String, output_path: String, format: String) -> Result<(), String>;
```

---

## PART 8: App Icon and Banner

### Step 8.1: Visual Assets (USE nanobanana MCP)

> **Use nanobanana MCP tools:**
> With `mcp__nanobanana__generate_image` tool:

**Images to generate:**

1. **App Icon (1024x1024)**
   - Prompt: "Modern app icon for AI dubbing software called TalkToTalk, abstract sound waves transforming into speech bubbles in different languages, cyan and dark blue gradient, minimalist geometric design, professional software icon style"
   - aspect_ratio: "1:1"
   - resolution: "high"

2. **Splash Screen Banner (1920x1080)**
   - Prompt: "Splash screen for AI dubbing desktop app, dark slate background, glowing cyan waveform visualization, futuristic tech aesthetic, TalkToTalk text in modern sans-serif font, professional software branding"
   - aspect_ratio: "16:9"

3. **Empty State Illustration (800x600)**
   - Prompt: "Illustration for empty project state, abstract microphone and video frame combined, soft glow effect, minimal lines, dark background with cyan accents"
   - aspect_ratio: "4:3"

---

## PART 9: Pipeline Modules Implementation

### Step 9.1: Whisper STT Module

`src-tauri/src/pipeline/transcribe.rs`:
- Load whisper-medium ONNX model
- Process audio chunks
- Return timestamped segments
- Unload model after completion

### Step 9.2: NLLB Translation Module

`src-tauri/src/pipeline/translate.rs`:
- Load NLLB model
- Translate segments maintaining context
- Support 200+ languages
- Unload after completion

### Step 9.3: XTTS Voice Cloning Module

`src-tauri/src/pipeline/clone.rs`:
- Extract voice characteristics from original
- Generate dubbed audio matching voice
- Maintain emotion/tone

### Step 9.4: Wav2Lip Sync Module

`src-tauri/src/pipeline/sync.rs`:
- Analyze lip movements
- Sync with dubbed audio
- Generate modified frames

### Step 9.5: Video Compositor

`src-tauri/src/pipeline/composite.rs`:
- Merge modified frames
- Mix audio tracks
- Export final video

---

## PART 10: Testing and Integration

### Step 10.1: Unit Tests

Tests to be written for each module:
- Database CRUD tests
- Model loading tests
- Audio processing tests
- Pipeline state transitions

### Step 10.2: Integration Test

End-to-end test:
1. Import test video
2. Run full pipeline
3. Verify output quality

---

## PART 11: Build and Packaging

### Step 11.1: Build Configuration

Edit `src-tauri/tauri.conf.json`:
- App identifier
- Window settings
- Bundle settings (MSI, DMG, AppImage)
- Updater configuration

### Step 11.2: Model Bundling

- Models will be distributed separately (download on first run)
- Create model manifest file
- Configure CDN URLs

---

## PART 12: Final Consolidation

### Step 12.1: Code Cleanup

- Remove unused imports
- Standardize error handling
- Add logging
- Add comments/docs

### Step 12.2: Final Testing and Running

```bash
# Development mode
cargo tauri dev

# Production build
cargo tauri build
```

### Step 12.3: Output Verification

- [ ] Does the application start?
- [ ] Can projects be created?
- [ ] Does video import work?
- [ ] Does the pipeline start?
- [ ] Is progress displayed?
- [ ] Are error states handled?
- [ ] Does export work?

---

## Summary: Execution Order

1. **Setup** (Step 1.1 - 1.2)
2. **Database** (Step 2.1 - 2.2)
3. **Model Manager** (Step 3.1 - 3.2)
4. **Pipeline Machine** (Step 4.1)
5. **Audio Engine** (Step 5.1 - 5.2)
6. **Frontend UI** (Step 6.1 - 6.2) → Use `frontend-design` plugin
7. **IPC Commands** (Step 7.1)
8. **Visuals** (Step 8.1) → Use `nanobanana` MCP
9. **Pipeline Modules** (Step 9.1 - 9.5)
10. **Tests** (Step 10.1 - 10.2)
11. **Build** (Step 11.1 - 11.2)
12. **Final** (Step 12.1 - 12.3)

---

## Notes

- Make sure the previous step is completed at each step
- Debug and fix in case of errors
- Keep memory usage under 8GB
- Pay attention to model load/unload lifecycle
- Save checkpoints regularly (for crash recovery)
