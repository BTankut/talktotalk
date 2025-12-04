import React from 'react';
import type { Segment } from '../../types';

interface TimelineProps {
  duration: number;
  currentTime: number;
  segments: Segment[];
  onSeek: (time: number) => void;
}

export const Timeline: React.FC<TimelineProps> = ({
  duration,
  currentTime,
  segments,
  onSeek,
}) => {
  // Guard against division by zero
  const safeDuration = duration > 0 ? duration : 1;

  const formatTime = (time: number) => {
    const safeTime = Number.isFinite(time) ? time : 0;
    const minutes = Math.floor(safeTime / 60);
    const seconds = Math.floor(safeTime % 60);
    return `${minutes}:${seconds.toString().padStart(2, '0')}`;
  };

  const generateTimeMarkers = () => {
    if (duration <= 0) return [0];
    const markers = [];
    const interval = duration < 60 ? 10 : duration < 300 ? 30 : 60;
    for (let t = 0; t <= duration; t += interval) {
      markers.push(t);
    }
    return markers;
  };

  const segmentColors = {
    pending: 'bg-[var(--color-text-muted)]/30',
    transcribed: 'bg-blue-500/50',
    translated: 'bg-purple-500/50',
    cloned: 'bg-amber-500/50',
    synced: 'bg-emerald-500/50',
    error: 'bg-red-500/50',
  };

  return (
    <div className="w-full bg-[var(--color-bg-secondary)] rounded-xl p-4 border border-[var(--color-border)]">
      {/* Time markers */}
      <div className="relative h-6 mb-2">
        {generateTimeMarkers().map((time) => (
          <div
            key={time}
            className="absolute flex flex-col items-center"
            style={{ left: `${(time / safeDuration) * 100}%` }}
          >
            <div className="w-px h-2 bg-[var(--color-text-muted)]/30" />
            <span className="text-[10px] font-mono text-[var(--color-text-muted)] -translate-x-1/2">
              {formatTime(time)}
            </span>
          </div>
        ))}
      </div>

      {/* Timeline track */}
      <div
        className="relative h-10 rounded-lg bg-[var(--color-bg-primary)] cursor-pointer overflow-hidden"
        onClick={(e) => {
          if (duration <= 0) return;
          const rect = e.currentTarget.getBoundingClientRect();
          const x = e.clientX - rect.left;
          const percent = x / rect.width;
          onSeek(percent * duration);
        }}
      >
        {/* Segment blocks */}
        {segments.map((segment) => (
          <div
            key={segment.id}
            className={`
              absolute top-1 bottom-1 rounded
              ${segmentColors[segment.status]}
              transition-colors duration-200
            `}
            style={{
              left: `${(segment.startTime / safeDuration) * 100}%`,
              width: `${((segment.endTime - segment.startTime) / safeDuration) * 100}%`,
            }}
          />
        ))}

        {/* Playhead */}
        <div
          className="absolute top-0 bottom-0 w-0.5 bg-[var(--color-accent)] shadow-[0_0_10px_var(--color-accent)]"
          style={{ left: `${(currentTime / safeDuration) * 100}%` }}
        >
          {/* Playhead handle */}
          <div className="absolute -top-1 left-1/2 -translate-x-1/2 w-3 h-3 rounded-full bg-[var(--color-accent)] shadow-lg" />
        </div>
      </div>

      {/* Legend */}
      <div className="flex items-center gap-4 mt-3 pt-3 border-t border-[var(--color-border)]">
        {[
          { label: 'Pending', color: 'bg-[var(--color-text-muted)]/30' },
          { label: 'Transcribed', color: 'bg-blue-500/50' },
          { label: 'Translated', color: 'bg-purple-500/50' },
          { label: 'Cloned', color: 'bg-amber-500/50' },
          { label: 'Synced', color: 'bg-emerald-500/50' },
        ].map((item) => (
          <div key={item.label} className="flex items-center gap-1.5">
            <div className={`w-3 h-3 rounded ${item.color}`} />
            <span className="text-[10px] text-[var(--color-text-muted)]">{item.label}</span>
          </div>
        ))}
      </div>
    </div>
  );
};
