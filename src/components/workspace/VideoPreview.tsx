import React, { useRef, useState, useEffect } from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { readBinaryFile } from '@tauri-apps/api/fs';
import { Button } from '../ui/Button';

interface VideoPreviewProps {
  videoPath: string | null;
  currentTime?: number;
  onTimeUpdate?: (time: number) => void;
  onDurationChange?: (duration: number) => void;
}

export const VideoPreview: React.FC<VideoPreviewProps> = ({
  videoPath,
  currentTime = 0,
  onTimeUpdate,
  onDurationChange,
}) => {
  const videoRef = useRef<HTMLVideoElement>(null);
  const [isPlaying, setIsPlaying] = useState(false);
  const [duration, setDuration] = useState(0);
  const [volume, setVolume] = useState(1);
  const [isMuted, setIsMuted] = useState(false);
  const [src, setSrc] = useState<string>('');
  const [loadError, setLoadError] = useState<string | null>(null);
  const blobUrlRef = useRef<string | null>(null);

  useEffect(() => {
    if (!videoPath) {
      setSrc('');
      setLoadError(null);
      return;
    }

    resolveAndSetSource(videoPath).catch((err) => {
      console.error('Failed to resolve video source', err);
      setLoadError(String(err));
    });
  }, [videoPath]);

  const resolveAndSetSource = async (path: string) => {
    // Cleanup previous blob URL
    if (blobUrlRef.current) {
      URL.revokeObjectURL(blobUrlRef.current);
      blobUrlRef.current = null;
    }

    setLoadError(null);

    // 1) Try convertFileSrc directly
    const candidate = resolveVideoSrc(path);
    if (candidate) {
      setSrc(candidate);
      if (videoRef.current) videoRef.current.load();
      return;
    }

    // 2) Fallback: read file as blob via fs plugin
    try {
      const data = await readBinaryFile(path);
      const blob = new Blob([new Uint8Array(data)], { type: 'video/mp4' });
      const url = URL.createObjectURL(blob);
      blobUrlRef.current = url;
      setSrc(url);
      if (videoRef.current) videoRef.current.load();
    } catch (e) {
      setLoadError(`Unable to load video file. ${e}`);
      setSrc('');
    }
  };

  useEffect(() => {
    if (videoRef.current && Math.abs(videoRef.current.currentTime - currentTime) > 0.5) {
      videoRef.current.currentTime = currentTime;
    }
  }, [currentTime]);

  const togglePlay = () => {
    if (!videoRef.current) return;

    if (isPlaying) {
      videoRef.current.pause();
    } else {
      videoRef.current.play();
    }
    setIsPlaying(!isPlaying);
  };

  const handleTimeUpdate = () => {
    if (videoRef.current && onTimeUpdate) {
      onTimeUpdate(videoRef.current.currentTime);
    }
  };

  const handleLoadedMetadata = () => {
    if (videoRef.current) {
      setDuration(videoRef.current.duration);
      onDurationChange?.(videoRef.current.duration);
    }
  };

  const formatTime = (time: number) => {
    const minutes = Math.floor(time / 60);
    const seconds = Math.floor(time % 60);
    return `${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}`;
  };

  const toggleMute = () => {
    if (videoRef.current) {
      videoRef.current.muted = !isMuted;
      setIsMuted(!isMuted);
    }
  };

  if (!videoPath) {
    return (
      <div className="relative w-full aspect-video rounded-xl overflow-hidden bg-[var(--color-bg-primary)] border border-[var(--color-border)]">
        <div className="absolute inset-0 flex flex-col items-center justify-center">
          <div className="w-16 h-16 mb-4 rounded-full bg-[var(--color-bg-surface)] flex items-center justify-center">
            <svg className="w-8 h-8 text-[var(--color-text-muted)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M15 10l4.553-2.276A1 1 0 0121 8.618v6.764a1 1 0 01-1.447.894L15 14M5 18h8a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z" />
            </svg>
          </div>
          <p className="text-[var(--color-text-muted)]">No video selected</p>
        </div>
        {/* Film strip border decoration */}
        <div className="absolute top-0 left-0 right-0 h-3 bg-[var(--color-bg-surface)] flex justify-around px-4">
          {[...Array(20)].map((_, i) => (
            <div key={i} className="w-1.5 h-1.5 bg-[var(--color-bg-primary)] rounded-sm" />
          ))}
        </div>
        <div className="absolute bottom-0 left-0 right-0 h-3 bg-[var(--color-bg-surface)] flex justify-around px-4">
          {[...Array(20)].map((_, i) => (
            <div key={i} className="w-1.5 h-1.5 bg-[var(--color-bg-primary)] rounded-sm" />
          ))}
        </div>
      </div>
    );
  }

  return (
    <div className="relative w-full rounded-xl overflow-hidden bg-black border border-[var(--color-border)]">
      {/* Video */}
      <video
        ref={videoRef}
        src={src}
        className="w-full aspect-video object-contain"
        preload="metadata"
        playsInline
        onTimeUpdate={handleTimeUpdate}
        onLoadedMetadata={handleLoadedMetadata}
        onPlay={() => setIsPlaying(true)}
        onPause={() => setIsPlaying(false)}
        onEnded={() => setIsPlaying(false)}
        onError={(e) => {
          const err = e.currentTarget.error;
          const message = err ? `${err.message} (code ${err.code})` : 'Unknown playback error';
          setLoadError(message);
          console.error("Video playback error:", err);
        }}
      />

      {loadError && (
        <div className="absolute inset-0 bg-black/70 text-white flex items-center justify-center text-sm px-6 text-center">
          <div>
            <p className="font-semibold mb-1">Video could not be loaded</p>
            <p className="text-white/70 break-all">{loadError}</p>
            <p className="text-white/60 mt-2">Path: {videoPath}</p>
          </div>
        </div>
      )}

      {/* Controls overlay */}
      <div className="absolute bottom-0 left-0 right-0 p-4 bg-gradient-to-t from-black/80 to-transparent">
        {/* Progress bar */}
        <div
          className="w-full h-1 mb-3 rounded-full bg-white/20 cursor-pointer overflow-hidden"
          onClick={(e) => {
            if (!videoRef.current) return;
            const rect = e.currentTarget.getBoundingClientRect();
            const percent = (e.clientX - rect.left) / rect.width;
            const target = duration > 0 ? percent * duration : 0;
            videoRef.current.currentTime = target;
          }}
        >
          <div
            className="h-full bg-[var(--color-accent)] transition-all"
            style={{ width: `${duration > 0 ? (currentTime / duration) * 100 : 0}%` }}
          />
        </div>

        {/* Controls */}
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-3">
            {/* Play/Pause */}
            <button
              onClick={togglePlay}
              className="w-10 h-10 flex items-center justify-center rounded-full bg-white/10 hover:bg-white/20 transition-colors"
            >
              {isPlaying ? (
                <svg className="w-5 h-5 text-white" fill="currentColor" viewBox="0 0 24 24">
                  <path d="M6 4h4v16H6V4zm8 0h4v16h-4V4z" />
                </svg>
              ) : (
                <svg className="w-5 h-5 text-white" fill="currentColor" viewBox="0 0 24 24">
                  <path d="M8 5v14l11-7z" />
                </svg>
              )}
            </button>

            {/* Volume */}
            <button
              onClick={toggleMute}
              className="p-2 rounded-lg hover:bg-white/10 transition-colors"
            >
              {isMuted ? (
                <svg className="w-5 h-5 text-white/70" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5.586 15H4a1 1 0 01-1-1v-4a1 1 0 011-1h1.586l4.707-4.707C10.923 3.663 12 4.109 12 5v14c0 .891-1.077 1.337-1.707.707L5.586 15z" />
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M17 14l2-2m0 0l2-2m-2 2l-2-2m2 2l2 2" />
                </svg>
              ) : (
                <svg className="w-5 h-5 text-white/70" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15.536 8.464a5 5 0 010 7.072m2.828-9.9a9 9 0 010 12.728M5.586 15H4a1 1 0 01-1-1v-4a1 1 0 011-1h1.586l4.707-4.707C10.923 3.663 12 4.109 12 5v14c0 .891-1.077 1.337-1.707.707L5.586 15z" />
                </svg>
              )}
            </button>

            {/* Time */}
            <span className="text-sm font-mono text-white/70">
              {formatTime(currentTime)} / {formatTime(duration)}
            </span>
          </div>

          {/* Fullscreen */}
          <button
            onClick={() => videoRef.current?.requestFullscreen()}
            className="p-2 rounded-lg hover:bg-white/10 transition-colors"
          >
            <svg className="w-5 h-5 text-white/70" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 8V4m0 0h4M4 4l5 5m11-1V4m0 0h-4m4 0l-5 5M4 16v4m0 0h4m-4 0l5-5m11 5l-5-5m5 5v-4m0 4h-4" />
            </svg>
          </button>
        </div>
      </div>
    </div>
  );
};

function resolveVideoSrc(path: string): string {
  // Tauri asset pipeline
  try {
    // @ts-expect-error: injected by Tauri at runtime
    if (typeof window !== 'undefined' && window.__TAURI_METADATA__) {
      // Always convert, even if already file://
      return convertFileSrc(path.replace('file://', ''));
    }
  } catch {
    // fall through
  }

  // Web or non-Tauri preview fallback
  if (path.startsWith('http://') || path.startsWith('https://') || path.startsWith('asset://')) {
    return path;
  }

  return path.startsWith('file://') ? path : `file://${path}`;
}
