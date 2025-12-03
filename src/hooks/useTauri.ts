import { useEffect, useState, useCallback } from 'react';
// import { listen, type UnlistenFn } from '@tauri-apps/api/event';
// import { invoke } from '@tauri-apps/api/core';
import { invoke, listen } from '../utils/tauri';
import type { WaveformData, ModelDownloadProgress, HardwareCapabilities } from '../types';

type UnlistenFn = () => void;

// Hook for listening to Tauri events
export function useTauriEvent<T>(
  eventName: string,
  callback: (payload: T) => void,
  deps: React.DependencyList = []
) {
  useEffect(() => {
    let unlisten: UnlistenFn | undefined;

    const setup = async () => {
      unlisten = await listen<T>(eventName, (event) => {
        callback(event.payload);
      });
    };

    setup();

    return () => {
      unlisten?.();
    };
  }, [eventName, ...deps]);
}

// Hook for getting waveform data
export function useWaveform(projectId: string | null) {
  const [waveform, setWaveform] = useState<WaveformData | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const fetchWaveform = useCallback(async () => {
    if (!projectId) return;

    setIsLoading(true);
    setError(null);

    try {
      const data = await invoke<WaveformData>('get_waveform', { projectId });
      setWaveform(data);
    } catch (err) {
      setError(String(err));
    } finally {
      setIsLoading(false);
    }
  }, [projectId]);

  useEffect(() => {
    fetchWaveform();
  }, [fetchWaveform]);

  return { waveform, isLoading, error, refresh: fetchWaveform };
}

// Hook for model download progress
export function useModelDownload() {
  const [downloads, setDownloads] = useState<Map<string, ModelDownloadProgress>>(new Map());

  useTauriEvent<ModelDownloadProgress>('model:download_progress', (progress) => {
    setDownloads((prev) => {
      const next = new Map(prev);
      next.set(progress.modelId, progress);
      return next;
    });
  });

  useTauriEvent<{ modelId: string }>('model:download_complete', ({ modelId }) => {
    setDownloads((prev) => {
      const next = new Map(prev);
      next.delete(modelId);
      return next;
    });
  });

  const getProgress = useCallback(
    (modelId: string) => downloads.get(modelId),
    [downloads]
  );

  const isDownloading = useCallback(
    (modelId: string) => downloads.has(modelId),
    [downloads]
  );

  return { downloads, getProgress, isDownloading };
}

// Hook for hardware info
export function useHardware() {
  const [hardware, setHardware] = useState<HardwareCapabilities | null>(null);
  const [isLoading, setIsLoading] = useState(true);

  useEffect(() => {
    const fetchHardware = async () => {
      try {
        const result = await invoke<{ hardware: HardwareCapabilities }>('get_model_status');
        setHardware(result.hardware);
      } catch (err) {
        console.error('Failed to get hardware info:', err);
      } finally {
        setIsLoading(false);
      }
    };

    fetchHardware();
  }, []);

  return { hardware, isLoading };
}

// Hook for file dialogs
export function useFileDialog() {
  const selectVideo = useCallback(async (): Promise<string | null> => {
    try {
      const result = await invoke<string | null>('select_video_file');
      return result;
    } catch (err) {
      console.error('Failed to select video:', err);
      return null;
    }
  }, []);

  const selectOutputPath = useCallback(async (defaultName: string): Promise<string | null> => {
    try {
      const result = await invoke<string | null>('select_output_path', { defaultName });
      return result;
    } catch (err) {
      console.error('Failed to select output path:', err);
      return null;
    }
  }, []);

  return { selectVideo, selectOutputPath };
}

// Hook for checking if app is ready
export function useAppReady() {
  const [isReady, setIsReady] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const checkReady = async () => {
      try {
        await invoke('health_check');
        setIsReady(true);
      } catch (err) {
        setError(String(err));
      }
    };

    checkReady();
  }, []);

  return { isReady, error };
}
