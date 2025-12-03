import { create } from 'zustand';
import { createActor } from 'xstate';
import { pipelineMachine, type PipelineContext } from '../machines/pipelineMachine';
import type { PipelineStage, Segment } from '../types';

// Helper to check if Tauri is available
const isTauriAvailable = () => {
  return typeof window !== 'undefined' && '__TAURI__' in window;
};

// Dynamic imports for Tauri APIs
const getTauriApis = async () => {
  if (!isTauriAvailable()) return null;
  const [{ invoke }, { listen }] = await Promise.all([
    import('@tauri-apps/api/core'),
    import('@tauri-apps/api/event'),
  ]);
  return { invoke, listen };
};

interface PipelineState {
  // XState actor
  actor: ReturnType<typeof createActor<typeof pipelineMachine>> | null;

  // Current state
  stage: PipelineStage;
  context: PipelineContext;

  // Actions
  initialize: () => Promise<void>;
  startPipeline: (projectId: string) => Promise<void>;
  pausePipeline: () => Promise<void>;
  resumePipeline: () => Promise<void>;
  cancelPipeline: () => Promise<void>;
  retryPipeline: () => void;
  cleanup: () => void;
}

export const usePipelineStore = create<PipelineState>((set, get) => ({
  actor: null,
  stage: 'idle',
  context: {
    projectId: null,
    progress: 0,
    currentSegment: 0,
    totalSegments: 0,
    stageProgress: 0,
    error: null,
    segments: [],
    startTime: null,
    estimatedTimeRemaining: null,
  },

  initialize: async () => {
    const { actor } = get();

    // Don't reinitialize if actor exists
    if (actor) return;

    const newActor = createActor(pipelineMachine);

    // Subscribe to state changes
    newActor.subscribe((snapshot) => {
      const stateName = typeof snapshot.value === 'string'
        ? snapshot.value
        : Object.keys(snapshot.value)[0];

      set({
        stage: stateName as PipelineStage,
        context: snapshot.context,
      });
    });

    newActor.start();
    set({ actor: newActor });

    // Setup backend event listeners only if Tauri is available
    try {
      const apis = await getTauriApis();
      if (!apis) {
        console.log('Tauri not available, skipping event listeners');
        return;
      }

      const { listen } = apis;

      // Listen for backend events
      listen<{ progress: number; segment_index?: number }>('pipeline:progress', (event) => {
        const { actor } = get();
        actor?.send({
          type: 'PROGRESS',
          progress: event.payload.progress,
          segmentIndex: event.payload.segment_index,
        });
      });

      listen<{ error: string }>('pipeline:error', (event) => {
        const { actor } = get();
        actor?.send({
          type: 'ERROR',
          error: event.payload.error,
        });
      });

      listen<{ stage: string; segments?: Segment[] }>('pipeline:stage_complete', (event) => {
        const { actor } = get();
        const segments = event.payload.segments || [];

        switch (event.payload.stage) {
          case 'extracting':
            actor?.send({ type: 'EXTRACT_COMPLETE' });
            break;
          case 'transcribing':
            actor?.send({ type: 'TRANSCRIBE_COMPLETE', segments });
            break;
          case 'translating':
            actor?.send({ type: 'TRANSLATE_COMPLETE', segments });
            break;
          case 'cloning':
            actor?.send({ type: 'CLONE_COMPLETE', segments });
            break;
          case 'syncing':
            actor?.send({ type: 'SYNC_COMPLETE', segments });
            break;
          case 'compositing':
            actor?.send({ type: 'COMPOSITE_COMPLETE' });
            break;
        }
      });
    } catch (error) {
      console.warn('Failed to setup Tauri event listeners:', error);
    }
  },

  startPipeline: async (projectId: string) => {
    const { actor } = get();
    if (!actor) return;

    try {
      const apis = await getTauriApis();
      if (apis) {
        // Start backend pipeline
        await apis.invoke('start_pipeline', { projectId });
      }

      // Send start event to state machine
      actor.send({ type: 'START', projectId });
    } catch (error) {
      actor.send({ type: 'ERROR', error: String(error) });
    }
  },

  pausePipeline: async () => {
    const { actor, context } = get();
    if (!actor || !context.projectId) return;

    try {
      const apis = await getTauriApis();
      if (apis) {
        await apis.invoke('pause_pipeline', { projectId: context.projectId });
      }
      actor.send({ type: 'PAUSE' });
    } catch (error) {
      console.error('Failed to pause pipeline:', error);
    }
  },

  resumePipeline: async () => {
    const { actor, context } = get();
    if (!actor || !context.projectId) return;

    try {
      const apis = await getTauriApis();
      if (apis) {
        await apis.invoke('resume_pipeline', { projectId: context.projectId });
      }
      actor.send({ type: 'RESUME' });
    } catch (error) {
      console.error('Failed to resume pipeline:', error);
    }
  },

  cancelPipeline: async () => {
    const { actor, context } = get();
    if (!actor || !context.projectId) return;

    try {
      const apis = await getTauriApis();
      if (apis) {
        await apis.invoke('cancel_pipeline', { projectId: context.projectId });
      }
      actor.send({ type: 'CANCEL' });
    } catch (error) {
      console.error('Failed to cancel pipeline:', error);
    }
  },

  retryPipeline: () => {
    const { actor } = get();
    actor?.send({ type: 'RETRY' });
  },

  cleanup: () => {
    const { actor } = get();
    actor?.stop();
    set({ actor: null, stage: 'idle' });
  },
}));
