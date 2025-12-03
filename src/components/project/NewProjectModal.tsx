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
          >
            Create Project
          </Button>
        </>
      }
    >
      <form onSubmit={handleSubmit} className="space-y-5">
        {/* Project Name */}
        <Input
          label="Project Name"
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="My Awesome Dubbing Project"
          error={error && !name.trim() ? 'Required' : undefined}
        />

        {/* Video File */}
        <div className="flex flex-col gap-1.5">
          <label className="text-sm font-medium text-[var(--color-text-secondary)]">
            Video File
          </label>
          <div className="flex gap-3">
            <div
              className={`
                flex-1 px-4 py-2.5 rounded-lg truncate
                bg-[var(--color-bg-surface)] border border-[var(--color-border)]
                ${videoPath ? 'text-[var(--color-text-primary)]' : 'text-[var(--color-text-muted)]'}
              `}
            >
              {videoPath || 'No file selected'}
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
            <span className="text-xs text-[var(--color-error)]">Required</span>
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
        <div className="flex items-start gap-3 p-4 rounded-xl bg-[var(--color-accent)]/5 border border-[var(--color-accent)]/10">
          <svg className="w-5 h-5 text-[var(--color-accent)] flex-shrink-0 mt-0.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
          </svg>
          <div className="text-sm">
            <p className="text-[var(--color-text-secondary)]">
              The source language will be auto-detected. Processing may take a while depending on video length.
            </p>
          </div>
        </div>

        {/* General error */}
        {error && name.trim() && videoPath && (
          <div className="p-3 rounded-lg bg-red-500/10 border border-red-500/20">
            <p className="text-sm text-red-400">{error}</p>
          </div>
        )}
      </form>
    </Modal>
  );
};
