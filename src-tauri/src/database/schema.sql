-- TalkToTalk Database Schema
-- Version: 1.0

-- Projects table
CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    source_video_path TEXT NOT NULL,
    source_language TEXT DEFAULT 'auto',
    target_language TEXT NOT NULL,
    status TEXT DEFAULT 'created' CHECK(status IN ('created', 'processing', 'paused', 'completed', 'error')),
    total_duration REAL DEFAULT 0,
    processed_duration REAL DEFAULT 0,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Segments table (transcription results)
CREATE TABLE IF NOT EXISTS segments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id TEXT NOT NULL,
    segment_index INTEGER NOT NULL,
    start_time REAL NOT NULL,
    end_time REAL NOT NULL,
    original_text TEXT,
    translated_text TEXT,
    speaker_id INTEGER DEFAULT 0,
    audio_path TEXT,
    lip_sync_path TEXT,
    status TEXT DEFAULT 'pending' CHECK(status IN ('pending', 'transcribed', 'translated', 'cloned', 'synced', 'error')),
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

-- Checkpoints table (for recovery)
CREATE TABLE IF NOT EXISTS checkpoints (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id TEXT NOT NULL,
    stage TEXT NOT NULL CHECK(stage IN ('extracting', 'transcribing', 'translating', 'cloning', 'syncing', 'compositing')),
    segment_index INTEGER DEFAULT 0,
    data BLOB,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

-- Settings table
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Speakers table (for voice profiles)
CREATE TABLE IF NOT EXISTS speakers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id TEXT NOT NULL,
    name TEXT DEFAULT 'Speaker',
    voice_embedding BLOB,
    sample_audio_path TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

-- Models table (track downloaded models)
CREATE TABLE IF NOT EXISTS models (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    model_type TEXT NOT NULL CHECK(model_type IN ('whisper', 'nllb', 'xtts', 'wav2lip')),
    file_path TEXT NOT NULL,
    file_size INTEGER DEFAULT 0,
    checksum TEXT,
    version TEXT DEFAULT '1.0',
    status TEXT DEFAULT 'pending' CHECK(status IN ('pending', 'downloading', 'ready', 'error')),
    download_progress REAL DEFAULT 0,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_segments_project_id ON segments(project_id);
CREATE INDEX IF NOT EXISTS idx_segments_status ON segments(status);
CREATE INDEX IF NOT EXISTS idx_checkpoints_project_id ON checkpoints(project_id);
CREATE INDEX IF NOT EXISTS idx_speakers_project_id ON speakers(project_id);
CREATE INDEX IF NOT EXISTS idx_models_type ON models(model_type);

-- Insert default settings
INSERT OR IGNORE INTO settings (key, value) VALUES
    ('theme', 'dark'),
    ('default_target_language', 'en'),
    ('use_gpu', 'auto'),
    ('max_memory_mb', '8192'),
    ('export_format', 'mp4'),
    ('export_quality', 'high');
