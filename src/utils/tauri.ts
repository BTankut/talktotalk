/**
 * Safe wrapper for Tauri APIs
 * Handles running in browser mode gracefully by providing mock implementations
 */

// Check if running in Tauri environment
const isTauri = () => {
  return typeof window !== 'undefined' && (
    '__TAURI_INTERNALS__' in window || 
    '__TAURI__' in window || 
    '__TAURI_IPC__' in window
  );
};

// Mock implementation for browser mode
const mockInvoke = async <T>(cmd: string, args?: any): Promise<T> => {
  console.warn(`[Tauri Mock] invoke('${cmd}', ${JSON.stringify(args)}) called in browser mode.`);
  
  // Return mock data based on command
  if (cmd === 'get_projects') return [] as any;
  if (cmd === 'health_check') return 'healthy' as any;
  if (cmd === 'get_model_status') return { 
    hardware: { 
      has_gpu: false, 
      cpu_cores: 4, 
      available_memory_mb: 8192 
    } 
  } as any;
  
  return null as any;
};

const mockListen = async <T>(event: string, handler: (event: any) => void) => {
  console.warn(`[Tauri Mock] listen('${event}') called in browser mode.`);
  return () => console.warn(`[Tauri Mock] unlisten('${event}') called.`);
};

// Dynamic import wrapper
let tauriCore: any = null;
let tauriEvent: any = null;

export const invoke = async <T>(cmd: string, args?: any): Promise<T> => {
  if (isTauri()) {
    try {
      if (!tauriCore) {
        tauriCore = await import('@tauri-apps/api/core');
      }
      return await tauriCore.invoke(cmd, args);
    } catch (e) {
      console.error(`Tauri invoke error (${cmd}):`, e);
      throw e;
    }
  }
  return mockInvoke<T>(cmd, args);
};

export const listen = async <T>(event: string, handler: (event: any) => void): Promise<() => void> => {
  if (isTauri()) {
    try {
      if (!tauriEvent) {
        tauriEvent = await import('@tauri-apps/api/event');
      }
      return await tauriEvent.listen(event, handler);
    } catch (e) {
      console.error(`Tauri listen error (${event}):`, e);
      throw e;
    }
  }
  return mockListen<T>(event, handler);
};
