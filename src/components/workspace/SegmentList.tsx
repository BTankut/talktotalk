import React from 'react';
import type { Segment } from '../../types';

interface SegmentListProps {
  segments: Segment[];
  currentSegmentIndex: number | null;
  onSegmentClick: (segment: Segment) => void;
  onSegmentEdit?: (segment: Segment) => void;
}

export const SegmentList: React.FC<SegmentListProps> = ({
  segments,
  currentSegmentIndex,
  onSegmentClick,
  onSegmentEdit,
}) => {
  const formatTime = (time: number) => {
    const minutes = Math.floor(time / 60);
    const seconds = Math.floor(time % 60);
    const ms = Math.floor((time % 1) * 100);
    return `${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}.${ms.toString().padStart(2, '0')}`;
  };

  const statusColors = {
    pending: 'bg-[var(--color-text-muted)]/20 text-[var(--color-text-muted)]',
    transcribed: 'bg-blue-500/10 text-blue-400',
    translated: 'bg-purple-500/10 text-purple-400',
    cloned: 'bg-amber-500/10 text-amber-400',
    synced: 'bg-emerald-500/10 text-emerald-400',
    error: 'bg-red-500/10 text-red-400',
  };

  if (segments.length === 0) {
    return (
      <div className="flex flex-col items-center justify-center h-full py-12">
        <div className="w-16 h-16 mb-4 rounded-full bg-[var(--color-bg-surface)] flex items-center justify-center">
          <svg className="w-8 h-8 text-[var(--color-text-muted)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M7 8h10M7 12h4m1 8l-4-4H5a2 2 0 01-2-2V6a2 2 0 012-2h14a2 2 0 012 2v8a2 2 0 01-2 2h-3l-4 4z" />
          </svg>
        </div>
        <p className="text-[var(--color-text-muted)] text-center">
          No segments yet.<br />
          Start processing to transcribe.
        </p>
      </div>
    );
  }

  return (
    <div className="h-full overflow-y-auto space-y-2 p-2">
      {segments.map((segment, index) => (
        <div
          key={segment.id}
          className={`
            p-3 rounded-xl border cursor-pointer
            transition-all duration-200
            ${
              currentSegmentIndex === index
                ? 'bg-[var(--color-accent)]/5 border-[var(--color-accent)]/30 shadow-[0_0_20px_rgba(6,214,214,0.1)]'
                : 'bg-[var(--color-bg-surface)] border-[var(--color-border)] hover:border-[var(--color-border-hover)]'
            }
          `}
          onClick={() => onSegmentClick(segment)}
        >
          {/* Header */}
          <div className="flex items-center justify-between mb-2">
            <div className="flex items-center gap-2">
              <span className="text-xs font-mono text-[var(--color-text-muted)]">
                #{(index + 1).toString().padStart(3, '0')}
              </span>
              <span className={`px-1.5 py-0.5 rounded text-[10px] font-medium uppercase ${statusColors[segment.status]}`}>
                {segment.status}
              </span>
            </div>
            <span className="text-xs font-mono text-[var(--color-text-muted)]">
              {formatTime(segment.startTime)} - {formatTime(segment.endTime)}
            </span>
          </div>

          {/* Original text */}
          {segment.originalText && (
            <div className="mb-2">
              <p className="text-sm text-[var(--color-text-secondary)] leading-relaxed">
                {segment.originalText}
              </p>
            </div>
          )}

          {/* Translated text */}
          {segment.translatedText && (
            <div className="pt-2 border-t border-[var(--color-border)]">
              <p className="text-sm text-[var(--color-text-primary)] leading-relaxed">
                {segment.translatedText}
              </p>
            </div>
          )}

          {/* Edit button (if editable) */}
          {onSegmentEdit && segment.translatedText && (
            <button
              onClick={(e) => {
                e.stopPropagation();
                onSegmentEdit(segment);
              }}
              className="
                mt-2 flex items-center gap-1.5 px-2 py-1 rounded-lg
                text-xs text-[var(--color-text-muted)]
                hover:bg-[var(--color-bg-hover)] hover:text-[var(--color-text-primary)]
                transition-colors
              "
            >
              <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" />
              </svg>
              Edit translation
            </button>
          )}
        </div>
      ))}
    </div>
  );
};
