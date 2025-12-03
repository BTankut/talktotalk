import React from 'react';

interface SidebarProps {
  currentPage: 'projects' | 'workspace' | 'settings';
  onNavigate: (page: 'projects' | 'workspace' | 'settings') => void;
}

export const Sidebar: React.FC<SidebarProps> = ({ currentPage, onNavigate }) => {
  const navItems = [
    {
      id: 'projects' as const,
      label: 'Projects',
      description: 'Manage dubbing projects',
      icon: (
        <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M19 11H5m14 0a2 2 0 012 2v6a2 2 0 01-2 2H5a2 2 0 01-2-2v-6a2 2 0 012-2m14 0V9a2 2 0 00-2-2M5 11V9a2 2 0 012-2m0 0V5a2 2 0 012-2h6a2 2 0 012 2v2M7 7h10" />
        </svg>
      ),
    },
    {
      id: 'workspace' as const,
      label: 'Workspace',
      description: 'Edit & preview',
      icon: (
        <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M15 10l4.553-2.276A1 1 0 0121 8.618v6.764a1 1 0 01-1.447.894L15 14M5 18h8a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z" />
        </svg>
      ),
    },
    {
      id: 'settings' as const,
      label: 'Settings',
      description: 'Configure app',
      icon: (
        <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
        </svg>
      ),
    },
  ];

  return (
    <aside className="w-20 lg:w-72 flex-shrink-0 h-full flex flex-col bg-[var(--color-bg-secondary)]/80 backdrop-blur-xl border-r border-[var(--color-border)]">
      {/* Logo Section */}
      <div className="h-20 flex items-center justify-center lg:justify-start lg:px-6 border-b border-[var(--color-border)] relative overflow-hidden">
        {/* Decorative glow */}
        <div className="absolute -top-10 -left-10 w-32 h-32 bg-[var(--color-accent)] opacity-10 blur-3xl rounded-full" />

        <div className="relative flex items-center gap-4">
          {/* Animated Logo Mark */}
          <div className="relative">
            <div className="w-10 h-10 rounded-xl bg-gradient-to-br from-[var(--color-accent-bright)] via-[var(--color-accent)] to-[var(--color-accent-muted)] flex items-center justify-center shadow-lg glow-accent">
              <svg className="w-5 h-5 text-[var(--color-bg-primary)]" fill="currentColor" viewBox="0 0 24 24">
                <path d="M12 1a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V4a3 3 0 0 0-3-3z"/>
                <path d="M19 10v2a7 7 0 0 1-14 0v-2"/>
                <line x1="12" y1="19" x2="12" y2="23"/>
                <line x1="8" y1="23" x2="16" y2="23"/>
              </svg>
            </div>
            {/* Pulse ring */}
            <div className="absolute inset-0 rounded-xl border-2 border-[var(--color-accent)] opacity-30 animate-ping" style={{ animationDuration: '2s' }} />
          </div>

          <div className="hidden lg:block">
            <h1 className="font-display font-bold text-xl text-gradient tracking-tight">
              TalkToTalk
            </h1>
            <p className="text-xs text-[var(--color-text-muted)] font-medium tracking-wide uppercase">
              AI Dubbing Studio
            </p>
          </div>
        </div>
      </div>

      {/* Navigation */}
      <nav className="flex-1 py-6 px-3 lg:px-4">
        <ul className="space-y-2">
          {navItems.map((item, index) => (
            <li key={item.id} className="animate-slide-up" style={{ animationDelay: `${index * 50}ms` }}>
              <button
                onClick={() => onNavigate(item.id)}
                className={`
                  group w-full flex items-center justify-center lg:justify-start gap-4
                  px-4 py-3.5 rounded-xl transition-all duration-300
                  ${
                    currentPage === item.id
                      ? 'bg-gradient-to-r from-[var(--color-accent)]/15 to-transparent text-[var(--color-accent)] border border-[var(--color-border-hover)] shadow-lg'
                      : 'text-[var(--color-text-secondary)] hover:bg-[var(--color-bg-surface)] hover:text-[var(--color-text-primary)] border border-transparent hover:border-[var(--color-border)]'
                  }
                `}
              >
                {/* Icon container with glow on active */}
                <div className={`
                  relative flex items-center justify-center
                  ${currentPage === item.id ? 'text-[var(--color-accent)]' : 'group-hover:text-[var(--color-text-primary)]'}
                `}>
                  {item.icon}
                  {currentPage === item.id && (
                    <div className="absolute inset-0 blur-md bg-[var(--color-accent)] opacity-40" />
                  )}
                </div>

                <div className="hidden lg:block flex-1 text-left">
                  <span className="block font-display font-medium text-sm">{item.label}</span>
                  <span className={`block text-xs mt-0.5 ${currentPage === item.id ? 'text-[var(--color-accent)]/60' : 'text-[var(--color-text-muted)]'}`}>
                    {item.description}
                  </span>
                </div>

                {/* Active indicator */}
                {currentPage === item.id && (
                  <div className="hidden lg:flex items-center">
                    <div className="w-1.5 h-1.5 rounded-full bg-[var(--color-accent)] animate-pulse shadow-[0_0_10px_var(--color-accent)]" />
                  </div>
                )}
              </button>
            </li>
          ))}
        </ul>
      </nav>

      {/* Decorative Waveform Separator */}
      <div className="px-4 lg:px-6">
        <div className="h-px bg-gradient-to-r from-transparent via-[var(--color-border-strong)] to-transparent" />
        <div className="py-4 flex justify-center gap-1">
          {[...Array(7)].map((_, i) => (
            <div
              key={i}
              className="w-0.5 bg-[var(--color-accent)]/30 rounded-full animate-waveform"
              style={{
                height: `${12 + Math.random() * 12}px`,
                animationDelay: `${i * 0.1}s`,
                animationDuration: `${0.6 + Math.random() * 0.4}s`,
              }}
            />
          ))}
        </div>
      </div>

      {/* Footer - System Status */}
      <div className="p-4 lg:p-5 border-t border-[var(--color-border)]">
        <div className="flex items-center justify-center lg:justify-start gap-3 px-2">
          <div className="relative">
            <div className="w-2.5 h-2.5 rounded-full bg-[var(--color-success)]" />
            <div className="absolute inset-0 rounded-full bg-[var(--color-success)] animate-ping opacity-50" />
          </div>
          <div className="hidden lg:block">
            <span className="text-xs text-[var(--color-text-secondary)] font-medium">Systems Online</span>
            <div className="text-[10px] text-[var(--color-text-muted)] font-mono mt-0.5">
              v0.1.0 • Local Processing
            </div>
          </div>
        </div>
      </div>
    </aside>
  );
};
