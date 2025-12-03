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
    <header className="h-20 flex-shrink-0 flex items-center justify-between px-8 border-b border-[var(--color-border)] bg-[var(--color-bg-secondary)]/60 backdrop-blur-xl relative overflow-hidden">
      {/* Subtle header glow */}
      <div className="absolute inset-0 bg-gradient-to-r from-[var(--color-accent)]/[0.02] via-transparent to-[var(--color-accent)]/[0.02] pointer-events-none" />

      {/* Bottom accent line */}
      <div className="absolute bottom-0 left-0 right-0 h-px bg-gradient-to-r from-transparent via-[var(--color-accent)]/20 to-transparent" />

      <div className="relative flex items-center gap-6">
        <div>
          <h1 className="font-display font-bold text-xl text-[var(--color-text-primary)] tracking-tight">
            {title}
          </h1>
          {subtitle && (
            <p className="text-sm text-[var(--color-text-muted)] font-medium mt-0.5">{subtitle}</p>
          )}
        </div>

        {/* Pipeline status indicator */}
        {isRunning && (
          <div className="flex items-center gap-4 px-5 py-2.5 rounded-xl bg-[var(--color-accent)]/10 border border-[var(--color-accent)]/30 backdrop-blur-sm">
            {/* Animated processing indicator */}
            <div className="relative">
              <div className="w-2.5 h-2.5 rounded-full bg-[var(--color-accent)]" />
              <div className="absolute inset-0 rounded-full bg-[var(--color-accent)] animate-ping opacity-50" />
            </div>

            <div className="flex flex-col">
              <span className="text-sm font-display font-semibold text-[var(--color-accent)]">
                {stageName}
              </span>
              <div className="w-32 mt-1">
                <Progress value={progress} size="sm" />
              </div>
            </div>

            {/* Percentage */}
            <span className="text-sm font-mono font-bold text-[var(--color-accent)]">
              {Math.round(progress)}%
            </span>
          </div>
        )}
      </div>

      {/* Actions */}
      {actions && (
        <div className="relative flex items-center gap-3">
          {actions}
        </div>
      )}
    </header>
  );
};
