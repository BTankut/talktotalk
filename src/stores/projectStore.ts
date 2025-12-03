import { create } from 'zustand';
// import { invoke } from '@tauri-apps/api/core';
import { invoke } from '../utils/tauri';
import type { Project, Segment } from '../types';

interface ProjectState {
  projects: Project[];
  currentProject: Project | null;
  segments: Segment[];
  isLoading: boolean;
  error: string | null;

  // Actions
  fetchProjects: () => Promise<void>;
  createProject: (name: string, videoPath: string, targetLang: string) => Promise<Project>;
  selectProject: (id: string) => Promise<void>;
  deleteProject: (id: string) => Promise<void>;
  updateProjectStatus: (id: string, status: Project['status']) => void;
  fetchSegments: (projectId: string) => Promise<void>;
  updateSegment: (segment: Segment) => void;
  clearError: () => void;
}

export const useProjectStore = create<ProjectState>((set, get) => ({
  projects: [],
  currentProject: null,
  segments: [],
  isLoading: false,
  error: null,

  fetchProjects: async () => {
    set({ isLoading: true, error: null });
    try {
      const projects = await invoke<Project[]>('get_projects');
      set({ projects, isLoading: false });
    } catch (error) {
      set({ error: String(error), isLoading: false });
    }
  },

  createProject: async (name: string, videoPath: string, targetLang: string) => {
    set({ isLoading: true, error: null });
    try {
      const project = await invoke<Project>('create_project', {
        name,
        videoPath,
        targetLang,
      });
      set((state) => ({
        projects: [project, ...state.projects],
        currentProject: project,
        isLoading: false,
      }));
      return project;
    } catch (error) {
      set({ error: String(error), isLoading: false });
      throw error;
    }
  },

  selectProject: async (id: string) => {
    set({ isLoading: true, error: null });
    try {
      const project = await invoke<Project>('get_project', { id });
      const segments = await invoke<Segment[]>('get_segments', { projectId: id });
      set({ currentProject: project, segments, isLoading: false });
    } catch (error) {
      set({ error: String(error), isLoading: false });
    }
  },

  deleteProject: async (id: string) => {
    set({ isLoading: true, error: null });
    try {
      await invoke('delete_project', { id });
      set((state) => ({
        projects: state.projects.filter((p) => p.id !== id),
        currentProject: state.currentProject?.id === id ? null : state.currentProject,
        segments: state.currentProject?.id === id ? [] : state.segments,
        isLoading: false,
      }));
    } catch (error) {
      set({ error: String(error), isLoading: false });
    }
  },

  updateProjectStatus: (id: string, status: Project['status']) => {
    set((state) => ({
      projects: state.projects.map((p) =>
        p.id === id ? { ...p, status } : p
      ),
      currentProject:
        state.currentProject?.id === id
          ? { ...state.currentProject, status }
          : state.currentProject,
    }));
  },

  fetchSegments: async (projectId: string) => {
    set({ isLoading: true, error: null });
    try {
      const segments = await invoke<Segment[]>('get_segments', { projectId });
      set({ segments, isLoading: false });
    } catch (error) {
      set({ error: String(error), isLoading: false });
    }
  },

  updateSegment: (segment: Segment) => {
    set((state) => ({
      segments: state.segments.map((s) =>
        s.id === segment.id ? segment : s
      ),
    }));
  },

  clearError: () => set({ error: null }),
}));
