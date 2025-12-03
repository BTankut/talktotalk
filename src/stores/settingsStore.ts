import { create } from 'zustand';
import { persist } from 'zustand/middleware';
import { invoke } from '@tauri-apps/api/core';
import type { Settings, Model, ModelManagerStatus } from '../types';

interface SettingsState extends Settings {
  // Model management
  models: Model[];
  modelStatus: ModelManagerStatus | null;
  downloadingModels: Set<string>;

  // Actions
  updateSetting: <K extends keyof Settings>(key: K, value: Settings[K]) => Promise<void>;
  loadSettings: () => Promise<void>;
  fetchModels: () => Promise<void>;
  fetchModelStatus: () => Promise<void>;
  downloadModel: (modelId: string) => Promise<void>;
  deleteModel: (modelId: string) => Promise<void>;
}

export const useSettingsStore = create<SettingsState>()(
  persist(
    (set, get) => ({
      // Default settings
      theme: 'dark',
      defaultTargetLanguage: 'en',
      useGpu: 'auto',
      maxMemoryMb: 8192,
      exportFormat: 'mp4',
      exportQuality: 'high',

      // Model state
      models: [],
      modelStatus: null,
      downloadingModels: new Set(),

      updateSetting: async <K extends keyof Settings>(key: K, value: Settings[K]) => {
        try {
          await invoke('set_setting', { key, value: String(value) });
          set({ [key]: value } as Pick<Settings, K>);
        } catch (error) {
          console.error('Failed to update setting:', error);
        }
      },

      loadSettings: async () => {
        try {
          const settings = await invoke<Record<string, string>>('get_all_settings');

          set({
            theme: (settings.theme as Settings['theme']) || 'dark',
            defaultTargetLanguage: settings.default_target_language || 'en',
            useGpu: (settings.use_gpu as Settings['useGpu']) || 'auto',
            maxMemoryMb: parseInt(settings.max_memory_mb || '8192', 10),
            exportFormat: (settings.export_format as Settings['exportFormat']) || 'mp4',
            exportQuality: (settings.export_quality as Settings['exportQuality']) || 'high',
          });
        } catch (error) {
          console.error('Failed to load settings:', error);
        }
      },

      fetchModels: async () => {
        try {
          const models = await invoke<Model[]>('get_models');
          set({ models });
        } catch (error) {
          console.error('Failed to fetch models:', error);
        }
      },

      fetchModelStatus: async () => {
        try {
          const modelStatus = await invoke<ModelManagerStatus>('get_model_status');
          set({ modelStatus });
        } catch (error) {
          console.error('Failed to fetch model status:', error);
        }
      },

      downloadModel: async (modelId: string) => {
        const { downloadingModels } = get();
        if (downloadingModels.has(modelId)) return;

        set({ downloadingModels: new Set([...downloadingModels, modelId]) });

        try {
          await invoke('download_model', { modelId });

          // Model download is handled by backend events
          // We just need to remove from downloading set when complete
        } catch (error) {
          console.error('Failed to start model download:', error);
          const updatedDownloading = new Set(get().downloadingModels);
          updatedDownloading.delete(modelId);
          set({ downloadingModels: updatedDownloading });
        }
      },

      deleteModel: async (modelId: string) => {
        try {
          await invoke('delete_model', { modelId });
          set((state) => ({
            models: state.models.map((m) =>
              m.id === modelId ? { ...m, status: 'pending', downloadProgress: 0 } : m
            ),
          }));
        } catch (error) {
          console.error('Failed to delete model:', error);
        }
      },
    }),
    {
      name: 'talktotalk-settings',
      partialize: (state) => ({
        theme: state.theme,
        defaultTargetLanguage: state.defaultTargetLanguage,
        useGpu: state.useGpu,
        maxMemoryMb: state.maxMemoryMb,
        exportFormat: state.exportFormat,
        exportQuality: state.exportQuality,
      }),
    }
  )
);
