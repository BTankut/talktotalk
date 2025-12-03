import { useEffect, useCallback, useMemo } from 'react';
import { usePipelineStore } from '../stores/pipelineStore';
import { getStageName } from '../machines/pipelineMachine';

export function usePipeline() {
  const {
    actor,
    stage,
    context,
    initialize,
    startPipeline,
    pausePipeline,
    resumePipeline,
    cancelPipeline,
    retryPipeline,
    cleanup,
  } = usePipelineStore();

  // Initialize actor on mount
  useEffect(() => {
    initialize();
    return () => cleanup();
  }, [initialize, cleanup]);

  const isRunning = useMemo(() => {
    return !['idle', 'complete', 'error', 'paused'].includes(stage);
  }, [stage]);

  const isPaused = stage === 'paused';
  const isComplete = stage === 'complete';
  const hasError = stage === 'error';
  const isIdle = stage === 'idle';

  const stageName = useMemo(() => getStageName(stage), [stage]);

  const formattedProgress = useMemo(() => {
    return `${Math.round(context.progress)}%`;
  }, [context.progress]);

  const estimatedTime = useMemo(() => {
    if (!context.startTime || context.progress === 0) return null;

    const elapsed = Date.now() - context.startTime;
    const estimatedTotal = (elapsed / context.progress) * 100;
    const remaining = estimatedTotal - elapsed;

    if (remaining <= 0) return null;

    const minutes = Math.floor(remaining / 60000);
    const seconds = Math.floor((remaining % 60000) / 1000);

    if (minutes > 0) {
      return `${minutes}m ${seconds}s remaining`;
    }
    return `${seconds}s remaining`;
  }, [context.startTime, context.progress]);

  const start = useCallback(
    async (projectId: string) => {
      await startPipeline(projectId);
    },
    [startPipeline]
  );

  const pause = useCallback(async () => {
    await pausePipeline();
  }, [pausePipeline]);

  const resume = useCallback(async () => {
    await resumePipeline();
  }, [resumePipeline]);

  const cancel = useCallback(async () => {
    await cancelPipeline();
  }, [cancelPipeline]);

  const retry = useCallback(() => {
    retryPipeline();
  }, [retryPipeline]);

  return {
    // State
    stage,
    stageName,
    progress: context.progress,
    formattedProgress,
    stageProgress: context.stageProgress,
    currentSegment: context.currentSegment,
    totalSegments: context.totalSegments,
    error: context.error,
    segments: context.segments,
    estimatedTime,

    // Computed
    isRunning,
    isPaused,
    isComplete,
    hasError,
    isIdle,
    isReady: actor !== null,

    // Actions
    start,
    pause,
    resume,
    cancel,
    retry,
  };
}

export function usePipelineProgress() {
  const { context, stage } = usePipelineStore();

  const stageWeights = useMemo(
    () => ({
      extracting: { start: 0, end: 10 },
      transcribing: { start: 10, end: 30 },
      translating: { start: 30, end: 45 },
      cloning: { start: 45, end: 70 },
      syncing: { start: 70, end: 90 },
      compositing: { start: 90, end: 100 },
    }),
    []
  );

  const currentStageInfo = useMemo(() => {
    const stageKey = stage as keyof typeof stageWeights;
    return stageWeights[stageKey] || null;
  }, [stage, stageWeights]);

  return {
    overall: context.progress,
    stageProgress: context.stageProgress,
    currentSegment: context.currentSegment,
    totalSegments: context.totalSegments,
    stageInfo: currentStageInfo,
  };
}
