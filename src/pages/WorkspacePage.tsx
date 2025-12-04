import React, { useState, useEffect } from 'react';
import { Header } from '../components/layout/Header';
import { Button } from '../components/ui/Button';
import { VideoPreview, Waveform, SegmentList, Timeline } from '../components/workspace';
import { PipelineProgress } from '../components/pipeline';
import { Modal } from '../components/ui/Modal';
import { useCurrentProject } from '../hooks/useProject';
import { usePipeline } from '../hooks/usePipeline';
import { useWaveform } from '../hooks/useTauri';
import type { Segment } from '../types';

interface WorkspacePageProps {
  projectId: string;
  onBack: () => void;
}

export const WorkspacePage: React.FC<WorkspacePageProps> = ({ projectId, onBack }) => {
  const { project, segments, isLoading, loadProject, refreshSegments } = useCurrentProject();
  const { start, isRunning, isComplete, hasError, stage } = usePipeline();
  const { waveform } = useWaveform(projectId);

  const [currentTime, setCurrentTime] = useState(0);
  const [duration, setDuration] = useState(0);
  const [currentSegmentIndex, setCurrentSegmentIndex] = useState<number | null>(null);
  const [showPipelineModal, setShowPipelineModal] = useState(false);

  useEffect(() => {
    loadProject(projectId);
  }, [projectId, loadProject]);

  useEffect(() => {
    if (isRunning || hasError || isComplete) {
      setShowPipelineModal(true);
    }
  }, [isRunning, hasError, isComplete]);

  const handleSegmentClick = (segment: Segment) => {
    setCurrentTime(segment.startTime);
    setCurrentSegmentIndex(segment.segmentIndex);
  };

  const handleStartProcessing = async () => {
    await start(projectId);
  };

  if (isLoading || !project) {
    return (
      <div className="h-full flex items-center justify-center">
        <div className="text-center">
          <div className="w-16 h-16 mb-4 mx-auto rounded-full bg-[var(--color-bg-surface)] flex items-center justify-center animate-pulse">
            <svg className="w-8 h-8 text-[var(--color-accent)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
            </svg>
          </div>
          <p className="text-[var(--color-text-muted)]">Loading project...</p>
        </div>
      </div>
    );
  }

  return (
    <div className="h-full flex flex-col">
      <Header
        title={project.name}
        subtitle={`${project.sourceLanguage === 'auto' ? 'Auto' : project.sourceLanguage.toUpperCase()} → ${project.targetLanguage.toUpperCase()}`}
        actions={
          <div className="flex items-center gap-3">
            {project.outputFileName && (
              <span className="text-xs font-mono text-[var(--color-text-muted)] px-2 py-1 rounded bg-[var(--color-bg-surface)] border border-[var(--color-border)]">
                Output: {project.outputFileName}
              </span>
            )}
            <Button variant="ghost" onClick={onBack}>
              <svg className="w-4 h-4 mr-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10 19l-7-7m0 0l7-7m-7 7h18" />
              </svg>
              Back
            </Button>
            {project.status === 'created' && (
              <Button variant="primary" onClick={handleStartProcessing}>
                <svg className="w-4 h-4 mr-2" fill="currentColor" viewBox="0 0 24 24">
                  <path d="M8 5v14l11-7z" />
                </svg>
                Start Processing
              </Button>
            )}
            {project.status === 'completed' && (
              <Button variant="primary">
                <svg className="w-4 h-4 mr-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-4l-4 4m0 0l-4-4m4 4V4" />
                </svg>
                Export Video
              </Button>
            )}
          </div>
        }
      />

      <div className="flex-1 flex overflow-hidden">
        {/* Left panel - Video & Waveform */}
        <div className="w-1/2 flex flex-col p-4 border-r border-[var(--color-border)]">
          {/* Video Preview */}
          <div className="mb-4">
            <VideoPreview
              videoPath={project.outputVideoPath || project.sourceVideoPath}
              currentTime={currentTime}
              onTimeUpdate={setCurrentTime}
              onDurationChange={setDuration}
            />
          </div>

          {/* Waveform */}
          <div className="mb-4">
            <Waveform
              data={waveform?.samples || null}
              duration={duration}
              currentTime={currentTime}
              segments={segments.map((s) => ({
                start: s.startTime,
                end: s.endTime,
              }))}
              onSeek={setCurrentTime}
            />
          </div>

          {/* Timeline */}
          <Timeline
            duration={duration}
            currentTime={currentTime}
            segments={segments}
            onSeek={setCurrentTime}
          />
        </div>

        {/* Right panel - Segments */}
        <div className="w-1/2 flex flex-col">
          <div className="flex items-center justify-between px-4 py-3 border-b border-[var(--color-border)]">
            <h3 className="font-display font-semibold text-[var(--color-text-primary)]">
              Segments
            </h3>
            <span className="text-sm text-[var(--color-text-muted)]">
              {segments.length} segment{segments.length !== 1 ? 's' : ''}
            </span>
          </div>
          <div className="flex-1 overflow-hidden">
            <SegmentList
              segments={segments}
              currentSegmentIndex={currentSegmentIndex}
              onSegmentClick={handleSegmentClick}
            />
          </div>
        </div>
      </div>

      {/* Pipeline Progress Modal */}
      <Modal
        isOpen={showPipelineModal}
        onClose={() => setShowPipelineModal(false)}
        size="lg"
      >
        <div className="py-6">
          <PipelineProgress onClose={() => setShowPipelineModal(false)} />
        </div>
      </Modal>
    </div>
  );
};
