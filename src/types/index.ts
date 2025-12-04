// Project types
export interface Project {
  id: string;
  name: string;
  sourceVideoPath: string;
  sourceLanguage: string;
  targetLanguage: string;
  status: ProjectStatus;
  totalDuration: number;
  processedDuration: number;
  createdAt: string;
  updatedAt: string;
  outputVideoPath?: string | null;
  outputFileName?: string | null;
  outputFileSize?: number | null;
  outputUpdatedAt?: string | null;
}

export type ProjectStatus = 'created' | 'processing' | 'paused' | 'completed' | 'error';

// Segment types
export interface Segment {
  id: number;
  projectId: string;
  segmentIndex: number;
  startTime: number;
  endTime: number;
  originalText: string | null;
  translatedText: string | null;
  speakerId: number;
  audioPath: string | null;
  lipSyncPath: string | null;
  status: SegmentStatus;
}

export type SegmentStatus = 'pending' | 'transcribed' | 'translated' | 'cloned' | 'synced' | 'error';

// Pipeline types
export type PipelineStage =
  | 'idle'
  | 'extracting'
  | 'transcribing'
  | 'translating'
  | 'cloning'
  | 'syncing'
  | 'compositing'
  | 'complete'
  | 'error'
  | 'paused';

export interface PipelineProgress {
  stage: PipelineStage;
  overallProgress: number;
  currentSegment: number;
  totalSegments: number;
  stageProgress: number;
  estimatedTimeRemaining: number | null;
}

// Model types
export interface Model {
  id: string;
  name: string;
  modelType: ModelType;
  filePath: string;
  fileSize: number;
  checksum: string | null;
  version: string;
  status: ModelStatus;
  downloadProgress: number;
}

export type ModelType = 'whisper' | 'nllb' | 'xtts' | 'wav2lip';
export type ModelStatus = 'pending' | 'downloading' | 'ready' | 'error';

export interface ModelDownloadProgress {
  modelId: string;
  downloadedBytes: number;
  totalBytes: number;
  progressPercent: number;
  status: 'pending' | 'downloading' | 'verifying' | 'completed' | 'failed';
}

// Hardware types
export interface HardwareCapabilities {
  hasGpu: boolean;
  gpuName: string | null;
  gpuVramMb: number | null;
  cpuCores: number;
  hasAvx2: boolean;
  availableMemoryMb: number;
}

export interface ModelManagerStatus {
  loadedModels: string[];
  memoryUsageMb: number;
  maxMemoryMb: number;
  hardware: HardwareCapabilities;
}

// Settings types
export interface Settings {
  theme: 'dark' | 'light';
  defaultTargetLanguage: string;
  useGpu: 'auto' | 'always' | 'never';
  maxMemoryMb: number;
  exportFormat: 'mp4' | 'webm' | 'mov';
  exportQuality: 'low' | 'medium' | 'high' | 'ultra';
}

// Language types
export interface Language {
  code: string;
  name: string;
  nativeNam: string;
}

export const SUPPORTED_LANGUAGES: Language[] = [
  { code: 'auto', name: 'Auto Detect', nativeNam: 'Auto' },
  { code: 'en', name: 'English', nativeNam: 'English' },
  { code: 'es', name: 'Spanish', nativeNam: 'Español' },
  { code: 'fr', name: 'French', nativeNam: 'Français' },
  { code: 'de', name: 'German', nativeNam: 'Deutsch' },
  { code: 'it', name: 'Italian', nativeNam: 'Italiano' },
  { code: 'pt', name: 'Portuguese', nativeNam: 'Português' },
  { code: 'ru', name: 'Russian', nativeNam: 'Русский' },
  { code: 'zh', name: 'Chinese', nativeNam: '中文' },
  { code: 'ja', name: 'Japanese', nativeNam: '日本語' },
  { code: 'ko', name: 'Korean', nativeNam: '한국어' },
  { code: 'ar', name: 'Arabic', nativeNam: 'العربية' },
  { code: 'hi', name: 'Hindi', nativeNam: 'हिन्दी' },
  { code: 'tr', name: 'Turkish', nativeNam: 'Türkçe' },
  { code: 'pl', name: 'Polish', nativeNam: 'Polski' },
  { code: 'nl', name: 'Dutch', nativeNam: 'Nederlands' },
  { code: 'sv', name: 'Swedish', nativeNam: 'Svenska' },
  { code: 'vi', name: 'Vietnamese', nativeNam: 'Tiếng Việt' },
  { code: 'th', name: 'Thai', nativeNam: 'ไทย' },
  { code: 'id', name: 'Indonesian', nativeNam: 'Bahasa Indonesia' },
];

// Event types for pipeline
export interface PipelineEvent {
  type: 'progress' | 'stage_change' | 'error' | 'complete';
  data: PipelineProgress | string;
}

// Waveform types
export interface WaveformData {
  samples: number[];
  sampleRate: number;
  duration: number;
}

// Speaker types
export interface Speaker {
  id: number;
  projectId: string;
  name: string;
  sampleAudioPath: string | null;
}
