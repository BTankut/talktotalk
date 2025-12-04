import React from 'react';
import type { Project } from '../../types';
import { Progress } from '../ui/Progress';

interface ProjectCardProps {
  project: Project;
  onClick: () => void;
  onDelete: () => void;
}

export const ProjectCard: React.FC<ProjectCardProps> = ({
  project,
  onClick,
  onDelete,
}) => {
  const formatSize = (bytes?: number | null) => {
    if (!bytes || bytes <= 0) return null;
    const units = ['B', 'KB', 'MB', 'GB'];
    let value = bytes;
    let idx = 0;
    while (value >= 1024 && idx < units.length - 1) {
      value /= 1024;
      idx++;
    }
    return `${value.toFixed(idx === 0 ? 0 : 1)} ${units[idx]}`;
  };

  const formatDateTime = (iso?: string | null) => {
    if (!iso) return null;
    const date = new Date(iso);
    return `${date.toLocaleDateString()} ${date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}`;
  };

  const statusConfig = {
    created: {
      color: 'text-[var(--color-text-muted)]',
      bg: 'bg-[var(--color-bg-surface)]',
      label: 'Ready',
      icon: (
        <svg className="w-3 h-3" fill="currentColor" viewBox="0 0 24 24">
          <circle cx="12" cy="12" r="8" />
        </svg>
      ),
    },
    processing: {
      color: 'text-[var(--color-accent)]',
      bg: 'bg-[var(--color-accent)]/10',
      label: 'Processing',
      icon: (
        <svg className="w-3 h-3 animate-spin" fill="none" viewBox="0 0 24 24">
          <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" />
          <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z" />
        </svg>
      ),
    },
    paused: {
      color: 'text-amber-400',
      bg: 'bg-amber-400/10',
      label: 'Paused',
      icon: (
        <svg className="w-3 h-3" fill="currentColor" viewBox="0 0 24 24">
          <rect x="6" y="4" width="4" height="16" rx="1" />
          <rect x="14" y="4" width="4" height="16" rx="1" />
        </svg>
      ),
    },
    completed: {
      color: 'text-emerald-400',
      bg: 'bg-emerald-400/10',
      label: 'Completed',
      icon: (
        <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
        </svg>
      ),
    },
    error: {
      color: 'text-red-400',
      bg: 'bg-red-400/10',
      label: 'Error',
      icon: (
        <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
        </svg>
      ),
    },
  };

  const status = statusConfig[project.status];
  const progress = project.totalDuration > 0
    ? (project.processedDuration / project.totalDuration) * 100
    : 0;

  return (
    <div
      className="
        group relative p-5 rounded-2xl
        bg-[var(--color-bg-elevated)]/80 backdrop-blur-sm
        border border-[var(--color-border)]
        hover:border-[var(--color-accent)]/30
        hover:bg-[var(--color-bg-surface)]
        transition-all duration-300 cursor-pointer
        hover:shadow-xl hover:shadow-[var(--color-accent)]/5
        hover:-translate-y-0.5
      "
      onClick={onClick}
    >
      {/* Hover glow effect */}
      <div className="absolute inset-0 rounded-2xl opacity-0 group-hover:opacity-100 transition-opacity duration-500 pointer-events-none overflow-hidden">
        <div className="absolute -top-24 -right-24 w-48 h-48 bg-[var(--color-accent)] opacity-[0.08] blur-3xl rounded-full" />
      </div>

      {/* Thumbnail with cinematic film strip */}
      <div className="relative h-36 mb-4 rounded-xl overflow-hidden bg-gradient-to-br from-[var(--color-bg-primary)] to-[var(--color-bg-surface)]">
        {/* Video icon */}
        <div className="absolute inset-0 flex items-center justify-center">
          <div className="w-16 h-16 rounded-full bg-[var(--color-bg-surface)]/50 flex items-center justify-center backdrop-blur-sm border border-[var(--color-border)]">
            <svg className="w-7 h-7 text-[var(--color-text-muted)] ml-1" fill="currentColor" viewBox="0 0 24 24">
              <path d="M8 5v14l11-7z" />
            </svg>
          </div>
        </div>

        {/* Film strip decoration - left */}
        <div className="absolute left-0 top-0 bottom-0 w-5 bg-[var(--color-bg-surface)]/80 flex flex-col justify-around py-2 border-r border-[var(--color-border)]">
          {[...Array(5)].map((_, i) => (
            <div key={i} className="w-2.5 h-3 mx-auto bg-[var(--color-bg-primary)] rounded-sm" />
          ))}
        </div>

        {/* Film strip decoration - right */}
        <div className="absolute right-0 top-0 bottom-0 w-5 bg-[var(--color-bg-surface)]/80 flex flex-col justify-around py-2 border-l border-[var(--color-border)]">
          {[...Array(5)].map((_, i) => (
            <div key={i} className="w-2.5 h-3 mx-auto bg-[var(--color-bg-primary)] rounded-sm" />
          ))}
        </div>

        {/* Status badge */}
        <div className={`absolute top-3 right-7 flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs font-semibold ${status.color} ${status.bg} backdrop-blur-sm border border-current/20`}>
          {status.icon}
          <span>{status.label}</span>
        </div>

        {/* Scanline effect on hover */}
        <div className="absolute inset-0 opacity-0 group-hover:opacity-100 transition-opacity pointer-events-none">
          <div className="absolute inset-0 bg-gradient-to-b from-transparent via-[var(--color-accent)]/5 to-transparent animate-scan" style={{ backgroundSize: '100% 8px' }} />
        </div>
      </div>

      {/* Content */}
      <div className="relative">
        <h3 className="font-display font-semibold text-[var(--color-text-primary)] truncate mb-1.5 group-hover:text-[var(--color-accent)] transition-colors">
          {project.name}
        </h3>

        {/* Language indicator */}
        <div className="flex items-center gap-2 mb-3">
          <span className="text-xs font-mono px-2 py-0.5 rounded bg-[var(--color-bg-surface)] text-[var(--color-text-muted)] border border-[var(--color-border)]">
            {project.sourceLanguage === 'auto' ? 'AUTO' : project.sourceLanguage.toUpperCase()}
          </span>
          <svg className="w-4 h-4 text-[var(--color-accent)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 7l5 5m0 0l-5 5m5-5H6" />
          </svg>
          <span className="text-xs font-mono px-2 py-0.5 rounded bg-[var(--color-accent)]/10 text-[var(--color-accent)] border border-[var(--color-accent)]/30">
            {project.targetLanguage.toUpperCase()}
          </span>
        </div>

        {/* Progress bar for processing projects */}
        {project.status === 'processing' && (
          <div className="mb-3">
            <Progress value={progress} size="sm" showLabel />
          </div>
        )}

        {/* Footer */}
        <div className="flex items-center justify-between pt-3 border-t border-[var(--color-border)]">
          <div className="text-xs text-[var(--color-text-muted)] font-mono flex items-center gap-2">
            <div className="flex items-center gap-1.5">
              <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M8 7V3m8 4V3m-9 8h10M5 21h14a2 2 0 002-2V7a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z" />
              </svg>
              {formatDateTime(project.outputUpdatedAt) || new Date(project.createdAt).toLocaleDateString()}
            </div>
            {formatSize(project.outputFileSize) && (
              <div className="flex items-center gap-1.5">
                <svg className="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M4 7h16M4 12h16M4 17h16" />
                </svg>
                {formatSize(project.outputFileSize)}
              </div>
            )}
          </div>
          <button
            onClick={(e) => {
              e.stopPropagation();
              onDelete();
            }}
            className="
              p-2 rounded-lg
              text-[var(--color-text-muted)] hover:text-red-400
              hover:bg-red-400/10
              opacity-0 group-hover:opacity-100
              transition-all duration-200
              border border-transparent hover:border-red-400/30
            "
            aria-label="Delete project"
          >
            <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
            </svg>
          </button>
        </div>
      </div>
    </div>
  );
};
