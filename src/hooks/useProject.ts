import { useCallback, useEffect } from 'react';
import { useProjectStore } from '../stores/projectStore';

export function useProjects() {
  const { projects, isLoading, error, fetchProjects, createProject, deleteProject, clearError } =
    useProjectStore();

  useEffect(() => {
    fetchProjects();
  }, [fetchProjects]);

  return {
    projects,
    isLoading,
    error,
    createProject,
    deleteProject,
    clearError,
    refresh: fetchProjects,
  };
}

export function useCurrentProject() {
  const { currentProject, segments, isLoading, selectProject, updateSegment, fetchSegments } =
    useProjectStore();

  const loadProject = useCallback(
    async (id: string) => {
      await selectProject(id);
    },
    [selectProject]
  );

  const refreshSegments = useCallback(async () => {
    if (currentProject) {
      await fetchSegments(currentProject.id);
    }
  }, [currentProject, fetchSegments]);

  return {
    project: currentProject,
    segments,
    isLoading,
    loadProject,
    updateSegment,
    refreshSegments,
  };
}

export function useProjectProgress() {
  const { currentProject } = useProjectStore();

  if (!currentProject) {
    return { progress: 0, duration: 0, processed: 0 };
  }

  const progress =
    currentProject.totalDuration > 0
      ? (currentProject.processedDuration / currentProject.totalDuration) * 100
      : 0;

  return {
    progress,
    duration: currentProject.totalDuration,
    processed: currentProject.processedDuration,
  };
}
