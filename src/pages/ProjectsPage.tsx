import React, { useState, useEffect } from 'react';
import { Header } from '../components/layout/Header';
import { PageContainer } from '../components/layout/MainContent';
import { Button } from '../components/ui/Button';
import { ProjectList, NewProjectModal } from '../components/project';
import { useProjects } from '../hooks/useProject';
import { toast } from '../components/ui/Toast';

interface ProjectsPageProps {
  onSelectProject: (id: string) => void;
}

export const ProjectsPage: React.FC<ProjectsPageProps> = ({ onSelectProject }) => {
  const [isNewProjectOpen, setIsNewProjectOpen] = useState(false);
  const { projects, isLoading, error, createProject, deleteProject, clearError, refresh } = useProjects();

  // Keyboard shortcut for new project
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'n' && !e.metaKey && !e.ctrlKey && !isNewProjectOpen) {
        const target = e.target as HTMLElement;
        if (target.tagName !== 'INPUT' && target.tagName !== 'TEXTAREA') {
          e.preventDefault();
          setIsNewProjectOpen(true);
        }
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [isNewProjectOpen]);

  useEffect(() => {
    if (error) {
      toast.error('Error', error);
      clearError();
    }
  }, [error, clearError]);

  const handleCreateProject = async (name: string, videoPath: string, targetLang: string) => {
    try {
      const project = await createProject(name, videoPath, targetLang);
      toast.success('Project Created', `"${name}" is ready for processing.`);
      onSelectProject(project.id);
    } catch (err) {
      throw err;
    }
  };

  const handleDeleteProject = async (id: string) => {
    const project = projects.find((p) => p.id === id);
    if (window.confirm(`Are you sure you want to delete "${project?.name}"?`)) {
      await deleteProject(id);
      toast.success('Project Deleted', 'The project has been removed.');
    }
  };

  return (
    <div className="h-full flex flex-col">
      <Header
        title="Projects"
        subtitle={`${projects.length} project${projects.length !== 1 ? 's' : ''}`}
        actions={
          <Button
            variant="primary"
            onClick={() => setIsNewProjectOpen(true)}
            leftIcon={
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
              </svg>
            }
          >
            New Project
          </Button>
        }
      />

      <PageContainer>
        <ProjectList
          projects={projects}
          onSelectProject={onSelectProject}
          onDeleteProject={handleDeleteProject}
          isLoading={isLoading}
        />
      </PageContainer>

      <NewProjectModal
        isOpen={isNewProjectOpen}
        onClose={() => setIsNewProjectOpen(false)}
        onSubmit={handleCreateProject}
      />
    </div>
  );
};
