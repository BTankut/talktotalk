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
  const statusColors = {
    created: 'text-[var(--color-text-muted)] bg-[var(--color-bg-surface)]',
    processing: 'text-[var(--color-accent)] bg-[var(--color-accent)]/10',
    paused: 'text-amber-400 bg-amber-400/10',
    completed: 'text-emerald-400 bg-emerald-400/10',
    error: 'text-red-400 bg-red-400/10',
  };

  const statusLabels = {
    created: 'Ready',
    processing: 'Processing',
    paused: 'Paused',
    completed: 'Completed',
    error: 'Error',
  };

  const progress = project.totalDuration > 0
    ? (project.processedDuration / project.totalDuration) * 100
    : 0;

  return (
    <div
      className="
        group relative p-5 rounded-2xl
        bg-[var(--color-bg-elevated)] border border-[var(--color-border)]
        hover:border-[var(--color-border-hover)] hover:bg-[var(--color-bg-surface)]
        transition-all duration-300 cursor-pointer
        hover:shadow-lg hover:shadow-black/20
      "
      onClick={onClick}
    >
      {/* Hover glow effect */}
      <div className="absolute inset-0 rounded-2xl opacity-0 group-hover:opacity-100 transition-opacity duration-300 pointer-events-none">
        <div className="absolute -top-20 -right-20 w-40 h-40 bg-[var(--color-accent)] opacity-5 blur-3xl rounded-full" />
      </div>

      {/* Thumbnail placeholder with film strip effect */}
      <div className="relative h-32 mb-4 rounded-xl overflow-hidden bg-[var(--color-bg-primary)]">
        <div className="absolute inset-0 flex items-center justify-center">
          <svg className="w-12 h-12 text-[var(--color-text-muted)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1} d="M15 10l4.553-2.276A1 1 0 0121 8.618v6.764a1 1 0 01-1.447.894L15 14M5 18h8a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z" />
          </svg>
        </div>
        {/* Film strip decoration */}
        <div className="absolute left-0 top-0 bottom-0 w-4 bg-[var(--color-bg-surface)] flex flex-col justify-around py-1">
          {[...Array(6)].map((_, i) => (
            <div key={i} className="w-2 h-2 mx-auto bg-[var(--color-bg-primary)] rounded-sm" />
          ))}
        </div>
        <div className="absolute right-0 top-0 bottom-0 w-4 bg-[var(--color-bg-surface)] flex flex-col justify-around py-1">
          {[...Array(6)].map((_, i) => (
            <div key={i} className="w-2 h-2 mx-auto bg-[var(--color-bg-primary)] rounded-sm" />
          ))}
        </div>

        {/* Status badge */}
        <div className={`absolute top-2 right-6 px-2 py-0.5 rounded-full text-xs font-medium ${statusColors[project.status]}`}>
          {statusLabels[project.status]}
        </div>
      </div>

      {/* Content */}
      <div className="relative">
        <h3 className="font-display font-semibold text-[var(--color-text-primary)] truncate mb-1">
          {project.name}
        </h3>
        <p className="text-sm text-[var(--color-text-muted)] mb-3">
          {project.sourceLanguage === 'auto' ? 'Auto' : project.sourceLanguage.toUpperCase()} → {project.targetLanguage.toUpperCase()}
        </p>

        {/* Progress bar for processing projects */}
        {project.status === 'processing' && (
          <div className="mb-3">
            <Progress value={progress} size="sm" showLabel />
          </div>
        )}

        {/* Footer */}
        <div className="flex items-center justify-between pt-3 border-t border-[var(--color-border)]">
          <span className="text-xs text-[var(--color-text-muted)] font-mono">
            {new Date(project.createdAt).toLocaleDateString()}
          </span>
          <button
            onClick={(e) => {
              e.stopPropagation();
              onDelete();
            }}
            className="
              p-1.5 rounded-lg
              text-[var(--color-text-muted)] hover:text-red-400
              hover:bg-red-400/10
              opacity-0 group-hover:opacity-100
              transition-all duration-200
            "
            aria-label="Delete project"
          >
            <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
            </svg>
          </button>
        </div>
      </div>
    </div>
  );
};
