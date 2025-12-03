import React from 'react';
import type { Project } from '../../types';
import { ProjectCard } from './ProjectCard';

interface ProjectListProps {
  projects: Project[];
  onSelectProject: (id: string) => void;
  onDeleteProject: (id: string) => void;
  isLoading?: boolean;
}

export const ProjectList: React.FC<ProjectListProps> = ({
  projects,
  onSelectProject,
  onDeleteProject,
  isLoading,
}) => {
  if (isLoading) {
    return (
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-6">
        {[...Array(4)].map((_, i) => (
          <div
            key={i}
            className="h-72 rounded-2xl bg-[var(--color-bg-elevated)]/50 animate-pulse relative overflow-hidden"
          >
            {/* Shimmer effect */}
            <div className="absolute inset-0 -translate-x-full animate-[shimmer_2s_infinite] bg-gradient-to-r from-transparent via-[var(--color-accent)]/5 to-transparent" />
          </div>
        ))}
      </div>
    );
  }

  if (projects.length === 0) {
    return (
      <div className="flex flex-col items-center justify-center py-24">
        {/* Empty state illustration */}
        <div className="relative w-40 h-40 mb-8">
          {/* Outer ring */}
          <div className="absolute inset-0 rounded-full bg-gradient-to-br from-[var(--color-accent)]/10 to-transparent" />

          {/* Middle ring */}
          <div className="absolute inset-4 rounded-full bg-[var(--color-bg-surface)] border border-[var(--color-border)] flex items-center justify-center">
            {/* Inner icon container */}
            <div className="relative">
              {/* Microphone/Video icon */}
              <svg
                className="w-14 h-14 text-[var(--color-accent)]"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
              >
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={1}
                  d="M15 10l4.553-2.276A1 1 0 0121 8.618v6.764a1 1 0 01-1.447.894L15 14M5 18h8a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z"
                />
              </svg>

              {/* Plus badge */}
              <div className="absolute -bottom-1 -right-1 w-6 h-6 rounded-full bg-[var(--color-accent)] flex items-center justify-center">
                <svg className="w-4 h-4 text-[var(--color-bg-primary)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
                </svg>
              </div>
            </div>
          </div>

          {/* Animated rings */}
          <div className="absolute inset-0 rounded-full border border-[var(--color-accent)]/20 animate-ping" style={{ animationDuration: '3s' }} />
          <div className="absolute inset-2 rounded-full border border-[var(--color-accent)]/10 animate-ping" style={{ animationDuration: '3s', animationDelay: '0.5s' }} />
        </div>

        <h3 className="font-display text-2xl font-bold text-[var(--color-text-primary)] mb-3">
          No projects yet
        </h3>
        <p className="text-[var(--color-text-muted)] text-center max-w-md mb-8 leading-relaxed">
          Create your first dubbing project to get started. Import a video and let AI handle translation, voice cloning, and lip sync.
        </p>

        {/* Keyboard hint */}
        <div className="flex items-center gap-3 px-5 py-3 rounded-xl bg-[var(--color-bg-surface)]/80 backdrop-blur-sm border border-[var(--color-border)]">
          <kbd className="flex items-center justify-center w-8 h-8 rounded-lg bg-[var(--color-bg-elevated)] text-sm font-mono font-bold text-[var(--color-accent)] border border-[var(--color-border)] shadow-[0_2px_0_var(--color-bg-primary)]">
            N
          </kbd>
          <span className="text-sm text-[var(--color-text-secondary)]">Press to create new project</span>
        </div>

        {/* Decorative waveform */}
        <div className="mt-12 flex items-center gap-1.5 opacity-30">
          {[...Array(12)].map((_, i) => (
            <div
              key={i}
              className="w-1 bg-[var(--color-accent)] rounded-full animate-waveform"
              style={{
                height: `${8 + Math.sin(i * 0.8) * 12 + Math.random() * 8}px`,
                animationDelay: `${i * 0.08}s`,
                animationDuration: `${0.5 + Math.random() * 0.5}s`,
              }}
            />
          ))}
        </div>
      </div>
    );
  }

  return (
    <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-6">
      {projects.map((project, index) => (
        <div
          key={project.id}
          className="animate-slide-up"
          style={{ animationDelay: `${index * 50}ms` }}
        >
          <ProjectCard
            project={project}
            onClick={() => onSelectProject(project.id)}
            onDelete={() => onDeleteProject(project.id)}
          />
        </div>
      ))}
    </div>
  );
};
