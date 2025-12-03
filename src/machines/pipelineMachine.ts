import { createMachine, assign } from 'xstate';
import type { PipelineStage, Segment } from '../types';

export interface PipelineContext {
  projectId: string | null;
  progress: number;
  currentSegment: number;
  totalSegments: number;
  stageProgress: number;
  error: string | null;
  segments: Segment[];
  startTime: number | null;
  estimatedTimeRemaining: number | null;
}

export type PipelineEvent =
  | { type: 'START'; projectId: string }
  | { type: 'PAUSE' }
  | { type: 'RESUME' }
  | { type: 'CANCEL' }
  | { type: 'RETRY' }
  | { type: 'EXTRACT_COMPLETE' }
  | { type: 'TRANSCRIBE_COMPLETE'; segments: Segment[] }
  | { type: 'TRANSLATE_COMPLETE'; segments: Segment[] }
  | { type: 'CLONE_COMPLETE'; segments: Segment[] }
  | { type: 'SYNC_COMPLETE'; segments: Segment[] }
  | { type: 'COMPOSITE_COMPLETE' }
  | { type: 'PROGRESS'; progress: number; segmentIndex?: number }
  | { type: 'ERROR'; error: string };

const initialContext: PipelineContext = {
  projectId: null,
  progress: 0,
  currentSegment: 0,
  totalSegments: 0,
  stageProgress: 0,
  error: null,
  segments: [],
  startTime: null,
  estimatedTimeRemaining: null,
};

export const pipelineMachine = createMachine({
  id: 'dubbing-pipeline',
  initial: 'idle',
  context: initialContext,
  types: {} as {
    context: PipelineContext;
    events: PipelineEvent;
  },
  states: {
    idle: {
      on: {
        START: {
          target: 'extracting',
          actions: assign({
            projectId: ({ event }) => event.projectId,
            progress: () => 0,
            currentSegment: () => 0,
            error: () => null,
            startTime: () => Date.now(),
          }),
        },
      },
    },

    extracting: {
      entry: assign({
        stageProgress: () => 0,
      }),
      on: {
        PROGRESS: {
          actions: assign({
            stageProgress: ({ event }) => event.progress,
            progress: ({ event }) => event.progress * 0.1, // 10% of total
          }),
        },
        EXTRACT_COMPLETE: {
          target: 'transcribing',
          actions: assign({
            progress: () => 10,
          }),
        },
        PAUSE: 'paused',
        CANCEL: {
          target: 'idle',
          actions: assign(initialContext),
        },
        ERROR: {
          target: 'error',
          actions: assign({
            error: ({ event }) => event.error,
          }),
        },
      },
    },

    transcribing: {
      entry: assign({
        stageProgress: () => 0,
      }),
      on: {
        PROGRESS: {
          actions: assign({
            stageProgress: ({ event }) => event.progress,
            currentSegment: ({ event }) => event.segmentIndex ?? 0,
            progress: ({ event }) => 10 + event.progress * 0.2, // 10-30% of total
          }),
        },
        TRANSCRIBE_COMPLETE: {
          target: 'translating',
          actions: assign({
            segments: ({ event }) => event.segments,
            totalSegments: ({ event }) => event.segments.length,
            progress: () => 30,
          }),
        },
        PAUSE: 'paused',
        CANCEL: {
          target: 'idle',
          actions: assign(initialContext),
        },
        ERROR: {
          target: 'error',
          actions: assign({
            error: ({ event }) => event.error,
          }),
        },
      },
    },

    translating: {
      entry: assign({
        stageProgress: () => 0,
      }),
      on: {
        PROGRESS: {
          actions: assign({
            stageProgress: ({ event }) => event.progress,
            currentSegment: ({ event }) => event.segmentIndex ?? 0,
            progress: ({ event }) => 30 + event.progress * 0.15, // 30-45% of total
          }),
        },
        TRANSLATE_COMPLETE: {
          target: 'cloning',
          actions: assign({
            segments: ({ event }) => event.segments,
            progress: () => 45,
          }),
        },
        PAUSE: 'paused',
        CANCEL: {
          target: 'idle',
          actions: assign(initialContext),
        },
        ERROR: {
          target: 'error',
          actions: assign({
            error: ({ event }) => event.error,
          }),
        },
      },
    },

    cloning: {
      entry: assign({
        stageProgress: () => 0,
      }),
      on: {
        PROGRESS: {
          actions: assign({
            stageProgress: ({ event }) => event.progress,
            currentSegment: ({ event }) => event.segmentIndex ?? 0,
            progress: ({ event }) => 45 + event.progress * 0.25, // 45-70% of total
          }),
        },
        CLONE_COMPLETE: {
          target: 'syncing',
          actions: assign({
            segments: ({ event }) => event.segments,
            progress: () => 70,
          }),
        },
        PAUSE: 'paused',
        CANCEL: {
          target: 'idle',
          actions: assign(initialContext),
        },
        ERROR: {
          target: 'error',
          actions: assign({
            error: ({ event }) => event.error,
          }),
        },
      },
    },

    syncing: {
      entry: assign({
        stageProgress: () => 0,
      }),
      on: {
        PROGRESS: {
          actions: assign({
            stageProgress: ({ event }) => event.progress,
            currentSegment: ({ event }) => event.segmentIndex ?? 0,
            progress: ({ event }) => 70 + event.progress * 0.2, // 70-90% of total
          }),
        },
        SYNC_COMPLETE: {
          target: 'compositing',
          actions: assign({
            segments: ({ event }) => event.segments,
            progress: () => 90,
          }),
        },
        PAUSE: 'paused',
        CANCEL: {
          target: 'idle',
          actions: assign(initialContext),
        },
        ERROR: {
          target: 'error',
          actions: assign({
            error: ({ event }) => event.error,
          }),
        },
      },
    },

    compositing: {
      entry: assign({
        stageProgress: () => 0,
      }),
      on: {
        PROGRESS: {
          actions: assign({
            stageProgress: ({ event }) => event.progress,
            progress: ({ event }) => 90 + event.progress * 0.1, // 90-100% of total
          }),
        },
        COMPOSITE_COMPLETE: {
          target: 'complete',
          actions: assign({
            progress: () => 100,
          }),
        },
        PAUSE: 'paused',
        CANCEL: {
          target: 'idle',
          actions: assign(initialContext),
        },
        ERROR: {
          target: 'error',
          actions: assign({
            error: ({ event }) => event.error,
          }),
        },
      },
    },

    complete: {
      type: 'final',
      entry: assign({
        estimatedTimeRemaining: () => 0,
      }),
    },

    error: {
      on: {
        RETRY: 'idle',
        CANCEL: {
          target: 'idle',
          actions: assign(initialContext),
        },
      },
    },

    paused: {
      on: {
        RESUME: [
          {
            target: 'extracting',
            guard: ({ context }) => context.progress < 10,
          },
          {
            target: 'transcribing',
            guard: ({ context }) => context.progress < 30,
          },
          {
            target: 'translating',
            guard: ({ context }) => context.progress < 45,
          },
          {
            target: 'cloning',
            guard: ({ context }) => context.progress < 70,
          },
          {
            target: 'syncing',
            guard: ({ context }) => context.progress < 90,
          },
          {
            target: 'compositing',
          },
        ],
        CANCEL: {
          target: 'idle',
          actions: assign(initialContext),
        },
      },
    },
  },
});

// Helper function to get stage name for display
export function getStageName(stage: PipelineStage): string {
  const stageNames: Record<PipelineStage, string> = {
    idle: 'Ready',
    extracting: 'Extracting Audio',
    transcribing: 'Transcribing Speech',
    translating: 'Translating Text',
    cloning: 'Cloning Voice',
    syncing: 'Syncing Lips',
    compositing: 'Compositing Video',
    complete: 'Complete',
    error: 'Error',
    paused: 'Paused',
  };
  return stageNames[stage];
}

// Helper function to get stage icon
export function getStageIcon(stage: PipelineStage): string {
  const stageIcons: Record<PipelineStage, string> = {
    idle: 'play',
    extracting: 'music',
    transcribing: 'mic',
    translating: 'globe',
    cloning: 'voice',
    syncing: 'lips',
    compositing: 'video',
    complete: 'check',
    error: 'x',
    paused: 'pause',
  };
  return stageIcons[stage];
}

export type PipelineMachineState = typeof pipelineMachine;
