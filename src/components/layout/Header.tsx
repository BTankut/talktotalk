import React from 'react';
import { usePipeline } from '../../hooks/usePipeline';
import { Progress } from '../ui/Progress';

interface HeaderProps {
  title: string;
  subtitle?: string;
  actions?: React.ReactNode;
}

export const Header: React.FC<HeaderProps> = ({ title, subtitle, actions }) => {
  const { isRunning, progress, stageName } = usePipeline();

  return (
    <header className="h-16 flex-shrink-0 flex items-center justify-between px-6 border-b border-[var(--color-border)] bg-[var(--color-bg-secondary)]/50 backdrop-blur-sm">
      <div className="flex items-center gap-4">
        <div>
          <h1 className="font-display font-semibold text-lg text-[var(--color-text-primary)]">
            {title}
          </h1>
          {subtitle && (
            <p className="text-sm text-[var(--color-text-muted)]">{subtitle}</p>
          )}
        </div>

        {/* Pipeline status indicator */}
        {isRunning && (
          <div className="flex items-center gap-3 px-4 py-1.5 rounded-full bg-[var(--color-accent)]/10 border border-[var(--color-accent)]/20">
            <div className="w-2 h-2 rounded-full bg-[var(--color-accent)] animate-pulse" />
            <span className="text-sm font-medium text-[var(--color-accent)]">
              {stageName}
            </span>
            <div className="w-24">
              <Progress value={progress} size="sm" />
            </div>
          </div>
        )}
      </div>

      {/* Actions */}
      {actions && <div className="flex items-center gap-3">{actions}</div>}
    </header>
  );
};
