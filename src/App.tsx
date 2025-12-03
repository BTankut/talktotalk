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
    <div className="h-screen flex overflow-hidden">
      <Sidebar currentPage={currentPage} onNavigate={handleNavigate} />
      <MainContent>{renderPage()}</MainContent>
      <ToastContainer />
    </div>
  );
}

export default App;
