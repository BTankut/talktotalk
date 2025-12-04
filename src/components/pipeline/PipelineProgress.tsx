import React from 'react';
import { usePipeline } from '../../hooks/usePipeline';
import { CircularProgress, Progress } from '../ui/Progress';
import { Button } from '../ui/Button';

interface PipelineProgressProps {
  onClose?: () => void;
}

export const PipelineProgress: React.FC<PipelineProgressProps> = ({ onClose }) => {
  const {
    stage,
    stageName,
    progress,
    stageProgress,
    currentSegment,
    totalSegments,
    error,
    estimatedTime,
    isRunning,
    isPaused,
    isComplete,
    hasError,
    pause,
    resume,
    cancel,
    retry,
  } = usePipeline();

  const stages = [
    { id: 'extracting', label: 'Extract Audio', icon: 'M9 19V6l12-3v13M9 19c0 1.105-1.343 2-3 2s-3-.895-3-2 1.343-2 3-2 3 .895 3 2zm12-3c0 1.105-1.343 2-3 2s-3-.895-3-2 1.343-2 3-2 3 .895 3 2zM9 10l12-3' },
    { id: 'transcribing', label: 'Transcribe', icon: 'M19 11a7 7 0 01-7 7m0 0a7 7 0 01-7-7m7 7v4m0 0H8m4 0h4m-4-8a3 3 0 01-3-3V5a3 3 0 116 0v6a3 3 0 01-3 3z' },
    { id: 'translating', label: 'Translate', icon: 'M3 5h12M9 3v2m1.048 9.5A18.022 18.022 0 016.412 9m6.088 9h7M11 21l5-10 5 10M12.751 5C11.783 10.77 8.07 15.61 3 18.129' },
    { id: 'cloning', label: 'Clone Voice', icon: 'M15.536 8.464a5 5 0 010 7.072m2.828-9.9a9 9 0 010 12.728M5.586 15H4a1 1 0 01-1-1v-4a1 1 0 011-1h1.586l4.707-4.707C10.923 3.663 12 4.109 12 5v14c0 .891-1.077 1.337-1.707.707L5.586 15z' },
    { id: 'syncing', label: 'Lip Sync', icon: 'M14.828 14.828a4 4 0 01-5.656 0M9 10h.01M15 10h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z' },
    { id: 'compositing', label: 'Composite', icon: 'M15 10l4.553-2.276A1 1 0 0121 8.618v6.764a1 1 0 01-1.447.894L15 14M5 18h8a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z' },
  ];

  const currentStageIndex = stages.findIndex((s) => s.id === stage);

  return (
    <div className="w-full max-w-2xl mx-auto">
      {/* Main progress */}
      <div className="flex items-center justify-center mb-8">
        <div className="relative">
          <CircularProgress value={progress} size={160} strokeWidth={8} showLabel={false} />
          <div className="absolute inset-0 flex flex-col items-center justify-center">
            <span className="text-3xl font-display font-bold text-gradient">
              {Math.round(progress)}%
            </span>
            {estimatedTime && (
              <span className="text-xs text-[var(--color-text-muted)] mt-1">
                {estimatedTime}
              </span>
            )}
          </div>
        </div>
      </div>

      {/* Current stage */}
      <div className="text-center mb-6">
        <h3 className="text-xl font-display font-semibold text-[var(--color-text-primary)] mb-1">
          {stageName}
        </h3>
        {totalSegments > 0 && (
          <p className="text-sm text-[var(--color-text-muted)]">
            Segment {currentSegment + 1} of {totalSegments}
          </p>
        )}
      </div>

      {/* Stage progress bar */}
      <div className="mb-8">
        <Progress value={stageProgress} size="md" animated />
      </div>

      {/* Stage indicators */}
      <div className="flex justify-between mb-8">
        {stages.map((s, index) => {
          const isActive = s.id === stage;
          const isComplete = index < currentStageIndex;
          const isPending = index > currentStageIndex;

          return (
            <div key={s.id} className="flex flex-col items-center">
              <div
                className={`
                  w-10 h-10 rounded-full flex items-center justify-center
                  transition-all duration-300
                  ${isActive ? 'bg-[var(--color-accent)] text-[var(--color-bg-primary)] animate-glow' : ''}
                  ${isComplete ? 'bg-emerald-500 text-white' : ''}
                  ${isPending ? 'bg-[var(--color-bg-surface)] text-[var(--color-text-muted)]' : ''}
                `}
              >
                {isComplete ? (
                  <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
                  </svg>
                ) : (
                  <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d={s.icon} />
                  </svg>
                )}
              </div>
              <span
                className={`
                  mt-2 text-xs font-medium
                  ${isActive ? 'text-[var(--color-accent)]' : 'text-[var(--color-text-muted)]'}
                `}
              >
                {s.label}
              </span>
            </div>
          );
        })}
      </div>

      {/* Error message */}
      {hasError && error && (
        <div className="mb-6 p-4 rounded-xl bg-red-500/10 border border-red-500/30">
          <div className="flex items-start gap-3">
            <svg className="w-5 h-5 text-red-400 flex-shrink-0 mt-0.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
            </svg>
            <div>
              <p className="text-sm font-medium text-red-400">Processing Error</p>
              <p className="text-sm text-[var(--color-text-secondary)] mt-1">{error}</p>
            </div>
          </div>
        </div>
      )}

      {/* Controls */}
      <div className="flex items-center justify-center gap-3">
        {isRunning && (
          <>
            <Button variant="secondary" onClick={pause}>
              <svg className="w-4 h-4 mr-2" fill="currentColor" viewBox="0 0 24 24">
                <path d="M6 4h4v16H6V4zm8 0h4v16h-4V4z" />
              </svg>
              Pause
            </Button>
            <Button variant="ghost" onClick={cancel}>
              Cancel
            </Button>
          </>
        )}

        {isPaused && (
          <>
            <Button variant="primary" onClick={resume}>
              <svg className="w-4 h-4 mr-2" fill="currentColor" viewBox="0 0 24 24">
                <path d="M8 5v14l11-7z" />
              </svg>
              Resume
            </Button>
            <Button variant="ghost" onClick={cancel}>
              Cancel
            </Button>
          </>
        )}

        {hasError && (
          <>
            <Button variant="primary" onClick={retry}>
              <svg className="w-4 h-4 mr-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
              </svg>
              Retry
            </Button>
            <Button variant="ghost" onClick={onClose}>
              Close
            </Button>
          </>
        )}

        {isComplete && (
          <Button variant="primary" onClick={onClose}>
            <svg className="w-4 h-4 mr-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
            </svg>
            Done
          </Button>
        )}
      </div>
    </div>
  );
};
