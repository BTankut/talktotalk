import React, { useState, useEffect } from 'react';
import { Sidebar } from './components/layout/Sidebar';
import { MainContent } from './components/layout/MainContent';
import { ToastContainer } from './components/ui/Toast';
import { ProjectsPage } from './pages/ProjectsPage';
import { WorkspacePage } from './pages/WorkspacePage';
import { SettingsPage } from './pages/SettingsPage';
import { usePipelineStore } from './stores/pipelineStore';

type Page = 'projects' | 'workspace' | 'settings';

function App() {
  const [currentPage, setCurrentPage] = useState<Page>('projects');
  const [selectedProjectId, setSelectedProjectId] = useState<string | null>(null);
  const { initialize: initPipeline } = usePipelineStore();

  // Initialize pipeline state machine
  useEffect(() => {
    initPipeline();
  }, [initPipeline]);

  const handleSelectProject = (id: string) => {
    setSelectedProjectId(id);
    setCurrentPage('workspace');
  };

  const handleBackToProjects = () => {
    setSelectedProjectId(null);
    setCurrentPage('projects');
  };

  const handleNavigate = (page: Page) => {
    if (page === 'workspace' && !selectedProjectId) {
      // Can't go to workspace without a project
      return;
    }
    setCurrentPage(page);
  };

  const renderPage = () => {
    switch (currentPage) {
      case 'projects':
        return <ProjectsPage onSelectProject={handleSelectProject} />;
      case 'workspace':
        if (!selectedProjectId) {
          return <ProjectsPage onSelectProject={handleSelectProject} />;
        }
        return (
          <WorkspacePage
            projectId={selectedProjectId}
            onBack={handleBackToProjects}
          />
        );
      case 'settings':
        return <SettingsPage />;
      default:
        return <ProjectsPage onSelectProject={handleSelectProject} />;
    }
  };

  return (
    <div className="h-screen flex overflow-hidden bg-[var(--color-bg-primary)] relative">
      {/* Atmospheric background mesh */}
      <div className="fixed inset-0 pointer-events-none">
        <div className="absolute top-0 left-1/4 w-[800px] h-[800px] bg-[var(--color-accent)] opacity-[0.02] blur-[150px] rounded-full" />
        <div className="absolute bottom-0 right-1/4 w-[600px] h-[600px] bg-[var(--color-accent-muted)] opacity-[0.03] blur-[120px] rounded-full" />
        <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[1000px] h-[1000px] bg-gradient-radial from-[var(--color-accent)]/[0.02] to-transparent rounded-full" />
      </div>

      {/* Film grain overlay */}
      <div className="film-grain" />

      {/* Main layout */}
      <Sidebar currentPage={currentPage} onNavigate={handleNavigate} />
      <MainContent>{renderPage()}</MainContent>
      <ToastContainer />
    </div>
  );
}

export default App;
