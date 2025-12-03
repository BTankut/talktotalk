import React, { useEffect } from 'react';
import { Header } from '../components/layout/Header';
import { PageContainer } from '../components/layout/MainContent';
import { Button } from '../components/ui/Button';
import { Select } from '../components/ui/Input';
import { Progress } from '../components/ui/Progress';
import { useSettingsStore } from '../stores/settingsStore';
import { useModelDownload } from '../hooks/useTauri';
import { SUPPORTED_LANGUAGES } from '../types';

export const SettingsPage: React.FC = () => {
  const {
    theme,
    defaultTargetLanguage,
    useGpu,
    maxMemoryMb,
    exportFormat,
    exportQuality,
    models,
    modelStatus,
    updateSetting,
    loadSettings,
    fetchModels,
    fetchModelStatus,
    downloadModel,
    deleteModel,
  } = useSettingsStore();

  const { getProgress, isDownloading } = useModelDownload();

  useEffect(() => {
    loadSettings();
    fetchModels();
    fetchModelStatus();
  }, [loadSettings, fetchModels, fetchModelStatus]);

  const languageOptions = SUPPORTED_LANGUAGES.filter((l) => l.code !== 'auto').map((l) => ({
    value: l.code,
    label: `${l.name} (${l.nativeNam})`,
  }));

  const formatBytes = (bytes: number) => {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return `${parseFloat((bytes / Math.pow(k, i)).toFixed(1))} ${sizes[i]}`;
  };

  return (
    <div className="h-full flex flex-col">
      <Header title="Settings" subtitle="Configure application preferences" />

      <PageContainer className="max-w-4xl mx-auto">
        <div className="space-y-8">
          {/* Model Management */}
          <section>
            <h2 className="text-lg font-display font-semibold text-[var(--color-text-primary)] mb-4">
              AI Models
            </h2>
            <div className="space-y-3">
              {models.map((model) => {
                const downloadProgress = getProgress(model.id);
                const downloading = isDownloading(model.id);

                return (
                  <div
                    key={model.id}
                    className="p-4 rounded-xl bg-[var(--color-bg-surface)] border border-[var(--color-border)]"
                  >
                    <div className="flex items-start justify-between">
                      <div>
                        <h3 className="font-medium text-[var(--color-text-primary)]">
                          {model.name}
                        </h3>
                        <p className="text-sm text-[var(--color-text-muted)] mt-0.5">
                          {model.modelType.toUpperCase()} • {formatBytes(model.fileSize)}
                        </p>
                      </div>
                      <div className="flex items-center gap-2">
                        {model.status === 'ready' ? (
                          <>
                            <span className="px-2 py-0.5 rounded-full text-xs font-medium bg-emerald-500/10 text-emerald-400">
                              Ready
                            </span>
                            <Button
                              variant="ghost"
                              size="sm"
                              onClick={() => deleteModel(model.id)}
                            >
                              Delete
                            </Button>
                          </>
                        ) : downloading ? (
                          <span className="px-2 py-0.5 rounded-full text-xs font-medium bg-[var(--color-accent)]/10 text-[var(--color-accent)]">
                            Downloading...
                          </span>
                        ) : (
                          <Button
                            variant="secondary"
                            size="sm"
                            onClick={() => downloadModel(model.id)}
                          >
                            Download
                          </Button>
                        )}
                      </div>
                    </div>
                    {downloading && downloadProgress && (
                      <div className="mt-3">
                        <Progress
                          value={downloadProgress.progressPercent}
                          size="sm"
                          showLabel
                        />
                      </div>
                    )}
                  </div>
                );
              })}
            </div>

            {modelStatus && (
              <div className="mt-4 p-4 rounded-xl bg-[var(--color-bg-elevated)] border border-[var(--color-border)]">
                <h4 className="text-sm font-medium text-[var(--color-text-secondary)] mb-2">
                  Hardware Status
                </h4>
                <div className="grid grid-cols-2 gap-4 text-sm">
                  <div>
                    <span className="text-[var(--color-text-muted)]">GPU: </span>
                    <span className="text-[var(--color-text-primary)]">
                      {modelStatus.hardware.gpuName || 'Not detected'}
                    </span>
                  </div>
                  <div>
                    <span className="text-[var(--color-text-muted)]">CPU Cores: </span>
                    <span className="text-[var(--color-text-primary)]">
                      {modelStatus.hardware.cpuCores}
                    </span>
                  </div>
                  <div>
                    <span className="text-[var(--color-text-muted)]">Memory: </span>
                    <span className="text-[var(--color-text-primary)]">
                      {modelStatus.memoryUsageMb}MB / {modelStatus.maxMemoryMb}MB
                    </span>
                  </div>
                  <div>
                    <span className="text-[var(--color-text-muted)]">AVX2: </span>
                    <span className="text-[var(--color-text-primary)]">
                      {modelStatus.hardware.hasAvx2 ? 'Supported' : 'Not supported'}
                    </span>
                  </div>
                </div>
              </div>
            )}
          </section>

          {/* Language Preferences */}
          <section>
            <h2 className="text-lg font-display font-semibold text-[var(--color-text-primary)] mb-4">
              Language
            </h2>
            <div className="grid grid-cols-2 gap-4">
              <Select
                label="Default Target Language"
                value={defaultTargetLanguage}
                onChange={(e) => updateSetting('defaultTargetLanguage', e.target.value)}
                options={languageOptions}
              />
            </div>
          </section>

          {/* Hardware Settings */}
          <section>
            <h2 className="text-lg font-display font-semibold text-[var(--color-text-primary)] mb-4">
              Performance
            </h2>
            <div className="grid grid-cols-2 gap-4">
              <Select
                label="GPU Acceleration"
                value={useGpu}
                onChange={(e) => updateSetting('useGpu', e.target.value as 'auto' | 'always' | 'never')}
                options={[
                  { value: 'auto', label: 'Auto (Recommended)' },
                  { value: 'always', label: 'Always use GPU' },
                  { value: 'never', label: 'CPU only' },
                ]}
              />
              <Select
                label="Max Memory Usage"
                value={maxMemoryMb.toString()}
                onChange={(e) => updateSetting('maxMemoryMb', parseInt(e.target.value, 10))}
                options={[
                  { value: '4096', label: '4 GB' },
                  { value: '8192', label: '8 GB' },
                  { value: '16384', label: '16 GB' },
                  { value: '32768', label: '32 GB' },
                ]}
              />
            </div>
          </section>

          {/* Export Settings */}
          <section>
            <h2 className="text-lg font-display font-semibold text-[var(--color-text-primary)] mb-4">
              Export
            </h2>
            <div className="grid grid-cols-2 gap-4">
              <Select
                label="Default Format"
                value={exportFormat}
                onChange={(e) => updateSetting('exportFormat', e.target.value as 'mp4' | 'webm' | 'mov')}
                options={[
                  { value: 'mp4', label: 'MP4 (H.264)' },
                  { value: 'webm', label: 'WebM (VP9)' },
                  { value: 'mov', label: 'MOV (ProRes)' },
                ]}
              />
              <Select
                label="Quality"
                value={exportQuality}
                onChange={(e) => updateSetting('exportQuality', e.target.value as 'low' | 'medium' | 'high' | 'ultra')}
                options={[
                  { value: 'low', label: 'Low (720p)' },
                  { value: 'medium', label: 'Medium (1080p)' },
                  { value: 'high', label: 'High (1440p)' },
                  { value: 'ultra', label: 'Ultra (4K)' },
                ]}
              />
            </div>
          </section>

          {/* About */}
          <section className="pt-8 border-t border-[var(--color-border)]">
            <div className="text-center text-[var(--color-text-muted)]">
              <h3 className="font-display font-bold text-xl text-gradient mb-2">
                TalkToTalk
              </h3>
              <p className="text-sm">
                Fully Offline AI Dubbing Application
              </p>
              <p className="text-xs mt-2">
                Version 0.1.0 • Built with Tauri & React
              </p>
            </div>
          </section>
        </div>
      </PageContainer>
    </div>
  );
};
