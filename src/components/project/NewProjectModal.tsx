import React, { useState } from 'react';
import { Modal } from '../ui/Modal';
import { Button } from '../ui/Button';
import { Input, Select } from '../ui/Input';
import { SUPPORTED_LANGUAGES } from '../../types';

interface NewProjectModalProps {
  isOpen: boolean;
  onClose: () => void;
  onSubmit: (name: string, videoPath: string, targetLang: string) => Promise<void>;
}

export const NewProjectModal: React.FC<NewProjectModalProps> = ({
  isOpen,
  onClose,
  onSubmit,
}) => {
  const [name, setName] = useState('');
  const [videoPath, setVideoPath] = useState('');
  const [targetLang, setTargetLang] = useState('en');
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleSelectVideo = async () => {
    try {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({
        multiple: false,
        filters: [
          {
            name: 'Video',
            extensions: ['mp4', 'mov', 'avi', 'mkv', 'webm'],
          },
        ],
      });

      if (selected && typeof selected === 'string') {
        setVideoPath(selected);
        // Auto-generate name from filename if empty
        if (!name) {
          const filename = selected.split('/').pop()?.split('.')[0] || '';
          setName(filename);
        }
      }
    } catch (err) {
      console.error('Failed to open file dialog:', err);
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);

    if (!name.trim()) {
      setError('Please enter a project name');
      return;
    }

    if (!videoPath) {
      setError('Please select a video file');
      return;
    }

    setIsLoading(true);
    try {
      await onSubmit(name.trim(), videoPath, targetLang);
      // Reset form
      setName('');
      setVideoPath('');
      setTargetLang('en');
      onClose();
    } catch (err) {
      setError(String(err));
    } finally {
      setIsLoading(false);
    }
  };

  const languageOptions = SUPPORTED_LANGUAGES.filter((l) => l.code !== 'auto').map(
    (lang) => ({
      value: lang.code,
      label: `${lang.name} (${lang.nativeNam})`,
    })
  );

  return (
    <Modal
      isOpen={isOpen}
      onClose={onClose}
      title="New Project"
      size="md"
      footer={
        <>
          <Button variant="ghost" onClick={onClose}>
            Cancel
          </Button>
          <Button
            variant="primary"
            onClick={handleSubmit}
            isLoading={isLoading}
            leftIcon={
              !isLoading && (
                <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
                </svg>
              )
            }
          >
            Create Project
          </Button>
        </>
      }
    >
      <form onSubmit={handleSubmit} className="space-y-6">
        {/* Project Name */}
        <Input
          label="Project Name"
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="My Awesome Dubbing Project"
          error={error && !name.trim() ? 'Required' : undefined}
          leftAddon={
            <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z" />
            </svg>
          }
        />

        {/* Video File */}
        <div className="flex flex-col gap-2">
          <label className="text-sm font-display font-medium text-[var(--color-text-secondary)]">
            Video File
          </label>
          <div className="flex gap-3">
            <div
              className={`
                flex-1 flex items-center gap-3 px-4 py-3 rounded-xl truncate
                bg-[var(--color-bg-surface)]/80 backdrop-blur-sm
                border border-[var(--color-border)]
                transition-all duration-200
                ${videoPath ? 'text-[var(--color-text-primary)]' : 'text-[var(--color-text-muted)]'}
              `}
            >
              <svg className="w-5 h-5 flex-shrink-0 text-[var(--color-text-muted)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M15 10l4.553-2.276A1 1 0 0121 8.618v6.764a1 1 0 01-1.447.894L15 14M5 18h8a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z" />
              </svg>
              <span className="truncate font-medium">
                {videoPath ? videoPath.split('/').pop() : 'No file selected'}
              </span>
            </div>
            <Button
              type="button"
              variant="secondary"
              onClick={handleSelectVideo}
              leftIcon={
                <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" />
                </svg>
              }
            >
              Browse
            </Button>
          </div>
          {error && !videoPath && (
            <span className="text-xs font-medium text-[var(--color-error)] flex items-center gap-1.5">
              <svg className="w-3.5 h-3.5" fill="currentColor" viewBox="0 0 20 20">
                <path fillRule="evenodd" d="M18 10a8 8 0 11-16 0 8 8 0 0116 0zm-7 4a1 1 0 11-2 0 1 1 0 012 0zm-1-9a1 1 0 00-1 1v4a1 1 0 102 0V6a1 1 0 00-1-1z" clipRule="evenodd" />
              </svg>
              Required
            </span>
          )}
        </div>

        {/* Target Language */}
        <Select
          label="Target Language"
          value={targetLang}
          onChange={(e) => setTargetLang(e.target.value)}
          options={languageOptions}
        />

        {/* Info */}
        <div className="flex items-start gap-4 p-4 rounded-xl bg-[var(--color-accent)]/5 border border-[var(--color-accent)]/20">
          <div className="w-10 h-10 rounded-lg bg-[var(--color-accent)]/10 flex items-center justify-center flex-shrink-0">
            <svg className="w-5 h-5 text-[var(--color-accent)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
            </svg>
          </div>
          <div className="text-sm">
            <p className="font-display font-medium text-[var(--color-text-primary)] mb-1">
              Auto Language Detection
            </p>
            <p className="text-[var(--color-text-muted)] leading-relaxed">
              The source language will be automatically detected. Processing time depends on video length and complexity.
            </p>
          </div>
        </div>

        {/* General error */}
        {error && name.trim() && videoPath && (
          <div className="flex items-start gap-3 p-4 rounded-xl bg-red-500/10 border border-red-500/20">
            <svg className="w-5 h-5 text-red-400 flex-shrink-0 mt-0.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
            </svg>
            <p className="text-sm text-red-400">{error}</p>
          </div>
        )}
      </form>
    </Modal>
  );
};
