import { create } from 'zustand';
import { persist, createJSONStorage } from 'zustand/middleware';
import { invoke } from '../utils/tauri';
import type { Settings, Model, ModelManagerStatus } from '../types';

interface SettingsState extends Settings {
  // Model management
  models: Model[];
  modelStatus: ModelManagerStatus | null;
  downloadingModels: Set<string>;
  settingsLoaded: boolean;

  // Actions
  updateSetting: <K extends keyof Settings>(key: K, value: Settings[K]) => Promise<void>;
  loadSettings: () => Promise<void>;
  fetchModels: () => Promise<void>;
  fetchModelStatus: () => Promise<void>;
  downloadModel: (modelId: string) => Promise<void>;
  deleteModel: (modelId: string) => Promise<void>;
}

const DEFAULT_SETTINGS: Settings = {
  theme: 'dark',
  defaultTargetLanguage: 'en',
  useGpu: 'auto',
  maxMemoryMb: 8192,
  exportFormat: 'mp4',
  exportQuality: 'high',
};

export const useSettingsStore = create<SettingsState>()(
  persist(
    (set, get) => ({
      // Default settings
      theme: DEFAULT_SETTINGS.theme,
      defaultTargetLanguage: DEFAULT_SETTINGS.defaultTargetLanguage,
      useGpu: DEFAULT_SETTINGS.useGpu,
      maxMemoryMb: DEFAULT_SETTINGS.maxMemoryMb,
      exportFormat: DEFAULT_SETTINGS.exportFormat,
      exportQuality: DEFAULT_SETTINGS.exportQuality,

      // Model state
      models: [],
      modelStatus: null,
      downloadingModels: new Set(),
      settingsLoaded: false,

      updateSetting: async <K extends keyof Settings>(key: K, value: Settings[K]) => {
        // Optimistically update local state so UI doesn't flicker if the backend write fails
        set((state) => ({
          ...state,
          [key]: value,
          settingsLoaded: true,
        }) as Pick<SettingsState, K | 'settingsLoaded'>);

        try {
          // Convert camelCase keys to snake_case for database storage
          const dbKey = key.replace(/[A-Z]/g, letter => `_${letter.toLowerCase()}`);
          console.log(`Saving setting: ${dbKey} = ${value}`);
          await invoke('set_setting', { key: dbKey, value: String(value) });
        } catch (error) {
          console.error('Failed to update setting:', error);
        }
      },

      loadSettings: async () => {
        if (get().settingsLoaded) {
          return;
        }

        try {
          console.log('Loading settings from database...');
          const settings = await invoke<Record<string, string> | null>('get_all_settings');
          if (!settings) {
            console.warn('No settings returned from backend, keeping defaults.');
            return;
          }
          console.log('Loaded settings:', settings);

          // If the user changed a setting while the DB call was in-flight, don't clobber it.
          if (get().settingsLoaded) {
            return;
          }

          const current = get();
          const migrations: { key: string; value: string }[] = [];
          const nextSettings: Partial<Settings> = {};

          const applySetting = <K extends keyof Settings>(key: K, value: Settings[K] | undefined) => {
            if (value === undefined) return;
            const defaultValue = DEFAULT_SETTINGS[key];
            const currentValue = current[key];

            // If the DB only has the default value but the user already changed it in-memory,
            // avoid clobbering the newer value.
            if (value === defaultValue && currentValue !== defaultValue) return;

            nextSettings[key] = value;
          };

          const stringSetting = (
            snakeKey: string,
            legacyKey: string | null,
            defaultValue: string
          ) => {
            const snakeVal = settings[snakeKey];
            const legacyVal = legacyKey ? settings[legacyKey] : undefined;
            const hasSnake = typeof snakeVal === 'string' && snakeVal.length > 0;
            const hasLegacy = typeof legacyVal === 'string' && legacyVal.length > 0;

            if (hasLegacy && (!hasSnake || snakeVal === defaultValue)) {
              migrations.push({ key: snakeKey, value: legacyVal! });
              return legacyVal;
            }

            return hasSnake ? snakeVal : undefined;
          };

          const numberSetting = (
            snakeKey: string,
            legacyKey: string | null,
            defaultValue: number
          ) => {
            const parse = (val?: string) => {
              const parsed = parseInt(val ?? '', 10);
              return Number.isFinite(parsed) ? parsed : undefined;
            };

            const snakeVal = parse(settings[snakeKey]);
            const legacyVal = legacyKey ? parse(settings[legacyKey]) : undefined;

            if (legacyVal !== undefined && (snakeVal === undefined || snakeVal === defaultValue)) {
              migrations.push({ key: snakeKey, value: String(legacyVal) });
              return legacyVal;
            }

            return snakeVal;
          };

          applySetting('theme', settings.theme as Settings['theme']);
          applySetting(
            'defaultTargetLanguage',
            stringSetting('default_target_language', 'defaultTargetLanguage', DEFAULT_SETTINGS.defaultTargetLanguage)
          );
          applySetting('useGpu', stringSetting('use_gpu', 'useGpu', DEFAULT_SETTINGS.useGpu) as Settings['useGpu'] | undefined);
          applySetting(
            'maxMemoryMb',
            numberSetting('max_memory_mb', 'maxMemoryMb', DEFAULT_SETTINGS.maxMemoryMb)
          );
          applySetting(
            'exportFormat',
            stringSetting('export_format', 'exportFormat', DEFAULT_SETTINGS.exportFormat) as Settings['exportFormat'] | undefined
          );
          applySetting(
            'exportQuality',
            stringSetting('export_quality', 'exportQuality', DEFAULT_SETTINGS.exportQuality) as Settings['exportQuality'] | undefined
          );

          if (Object.keys(nextSettings).length > 0) {
            set({
              ...nextSettings,
              settingsLoaded: true,
            });
          } else {
            set({ settingsLoaded: true });
          }

          if (migrations.length > 0) {
            await Promise.all(
              migrations.map(({ key, value }) => invoke('set_setting', { key, value }))
            );
          }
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
      storage: createJSONStorage(() => localStorage),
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
