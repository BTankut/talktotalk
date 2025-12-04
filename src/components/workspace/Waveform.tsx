import React, { useRef, useEffect, useState } from 'react';

interface WaveformProps {
  data: number[] | null;
  duration: number;
  currentTime: number;
  segments?: { start: number; end: number; color?: string }[];
  onSeek?: (time: number) => void;
  height?: number;
}

export const Waveform: React.FC<WaveformProps> = ({
  data,
  duration,
  currentTime,
  segments = [],
  onSeek,
  height = 80,
}) => {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  const [hoveredTime, setHoveredTime] = useState<number | null>(null);

  // Guard against division by zero
  const safeDuration = duration > 0 ? duration : 1;

  useEffect(() => {
    const canvas = canvasRef.current;
    const container = containerRef.current;
    if (!canvas || !container || !data || data.length === 0) return;

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    // Set canvas dimensions
    const dpr = window.devicePixelRatio || 1;
    const rect = container.getBoundingClientRect();
    canvas.width = rect.width * dpr;
    canvas.height = height * dpr;
    canvas.style.width = `${rect.width}px`;
    canvas.style.height = `${height}px`;
    ctx.scale(dpr, dpr);

    const width = rect.width;
    const centerY = height / 2;
    const barWidth = Math.max(2, width / data.length - 1);
    const gap = 1;

    // Clear canvas
    ctx.clearRect(0, 0, width, height);

    // Draw segments background
    segments.forEach((segment) => {
      const startX = (segment.start / safeDuration) * width;
      const endX = (segment.end / safeDuration) * width;
      ctx.fillStyle = segment.color || 'rgba(6, 214, 214, 0.1)';
      ctx.fillRect(startX, 0, endX - startX, height);
    });

    // Draw waveform bars
    data.forEach((amplitude, i) => {
      const x = (i / data.length) * width;
      const barHeight = amplitude * (height - 10);
      const timeAtBar = (i / data.length) * safeDuration;
      const isPast = timeAtBar <= currentTime;

      // Gradient for past/future
      ctx.fillStyle = isPast
        ? 'rgba(6, 214, 214, 0.8)'
        : 'rgba(139, 153, 168, 0.3)';

      // Draw bar (mirrored)
      ctx.beginPath();
      ctx.roundRect(x, centerY - barHeight / 2, barWidth, barHeight, 1);
      ctx.fill();
    });

    // Draw playhead
    const playheadX = (currentTime / safeDuration) * width;
    ctx.strokeStyle = '#00ffff';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(playheadX, 0);
    ctx.lineTo(playheadX, height);
    ctx.stroke();

    // Draw playhead glow
    const gradient = ctx.createLinearGradient(playheadX - 20, 0, playheadX + 20, 0);
    gradient.addColorStop(0, 'rgba(6, 214, 214, 0)');
    gradient.addColorStop(0.5, 'rgba(6, 214, 214, 0.3)');
    gradient.addColorStop(1, 'rgba(6, 214, 214, 0)');
    ctx.fillStyle = gradient;
    ctx.fillRect(playheadX - 20, 0, 40, height);

  }, [data, safeDuration, currentTime, segments, height]);

  const handleClick = (e: React.MouseEvent<HTMLDivElement>) => {
    if (!containerRef.current || !onSeek || duration <= 0) return;
    const rect = containerRef.current.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const percent = x / rect.width;
    onSeek(percent * duration);
  };

  const handleMouseMove = (e: React.MouseEvent<HTMLDivElement>) => {
    if (!containerRef.current || duration <= 0) return;
    const rect = containerRef.current.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const percent = x / rect.width;
    setHoveredTime(percent * duration);
  };

  const formatTime = (time: number) => {
    const safeTime = Number.isFinite(time) ? time : 0;
    const minutes = Math.floor(safeTime / 60);
    const seconds = Math.floor(safeTime % 60);
    return `${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}`;
  };

  if (!data || data.length === 0) {
    return (
      <div
        className="relative w-full rounded-lg overflow-hidden bg-[var(--color-bg-surface)]"
        style={{ height }}
      >
        <div className="absolute inset-0 flex items-center justify-center">
          {/* Animated placeholder bars */}
          <div className="flex items-center gap-1">
            {[...Array(30)].map((_, i) => (
              <div
                key={i}
                className="w-1 bg-[var(--color-text-muted)]/20 rounded-full"
                style={{
                  height: 10 + Math.random() * 40,
                  animation: `waveform-animate ${0.5 + Math.random() * 0.5}s ease-in-out infinite`,
                  animationDelay: `${i * 0.05}s`,
                }}
              />
            ))}
          </div>
        </div>
      </div>
    );
  }

  return (
    <div
      ref={containerRef}
      className="relative w-full rounded-lg overflow-hidden bg-[var(--color-bg-surface)] cursor-pointer"
      style={{ height }}
      onClick={handleClick}
      onMouseMove={handleMouseMove}
      onMouseLeave={() => setHoveredTime(null)}
    >
      <canvas ref={canvasRef} className="w-full h-full" />

      {/* Hover time tooltip */}
      {hoveredTime !== null && (
        <div
          className="absolute top-1 px-2 py-0.5 rounded bg-[var(--color-bg-elevated)] text-xs font-mono text-[var(--color-accent)] pointer-events-none"
          style={{
            left: `${(hoveredTime / safeDuration) * 100}%`,
            transform: 'translateX(-50%)',
          }}
        >
          {formatTime(hoveredTime)}
        </div>
      )}
    </div>
  );
};
