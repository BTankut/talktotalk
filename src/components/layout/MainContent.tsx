import React from 'react';

interface MainContentProps {
  children: React.ReactNode;
  className?: string;
}

export const MainContent: React.FC<MainContentProps> = ({ children, className = '' }) => {
  return (
    <main className={`flex-1 overflow-hidden relative ${className}`}>
      {/* Subtle inner shadow */}
      <div className="absolute inset-0 shadow-[inset_0_1px_0_rgba(255,255,255,0.02)] pointer-events-none z-10" />
      {children}
    </main>
  );
};

interface PageContainerProps {
  children: React.ReactNode;
  className?: string;
}

export const PageContainer: React.FC<PageContainerProps> = ({ children, className = '' }) => {
  return (
    <div className={`h-full overflow-auto p-8 ${className}`}>
      {children}
    </div>
  );
};
