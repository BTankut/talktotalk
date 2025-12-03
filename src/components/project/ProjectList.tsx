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
            className="h-64 rounded-2xl bg-[var(--color-bg-elevated)] animate-pulse"
          />
        ))}
      </div>
    );
  }

  if (projects.length === 0) {
    return (
      <div className="flex flex-col items-center justify-center py-20">
        {/* Empty state illustration */}
        <div className="relative w-32 h-32 mb-6">
          <div className="absolute inset-0 rounded-full bg-[var(--color-accent)]/5" />
          <div className="absolute inset-4 rounded-full bg-[var(--color-accent)]/10 flex items-center justify-center">
            <svg
              className="w-12 h-12 text-[var(--color-accent-muted)]"
              fill="none"
              stroke="currentColor"
              viewBox="0 0 24 24"
            >
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                strokeWidth={1.5}
                d="M15 10l4.553-2.276A1 1 0 0121 8.618v6.764a1 1 0 01-1.447.894L15 14M5 18h8a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z"
              />
            </svg>
          </div>
          {/* Decorative rings */}
          <div className="absolute inset-0 rounded-full border border-[var(--color-accent)]/20 animate-ping" />
        </div>

        <h3 className="font-display text-xl font-semibold text-[var(--color-text-primary)] mb-2">
          No projects yet
        </h3>
        <p className="text-[var(--color-text-muted)] text-center max-w-sm mb-6">
          Create your first dubbing project to get started. Import a video and let AI handle the rest.
        </p>

        {/* Hint */}
        <div className="flex items-center gap-2 px-4 py-2 rounded-full bg-[var(--color-bg-surface)] border border-[var(--color-border)]">
          <kbd className="px-2 py-0.5 rounded bg-[var(--color-bg-elevated)] text-xs font-mono text-[var(--color-text-muted)]">
            N
          </kbd>
          <span className="text-sm text-[var(--color-text-muted)]">to create new project</span>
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
