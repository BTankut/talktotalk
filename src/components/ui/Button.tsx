import React from 'react';

interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: 'primary' | 'secondary' | 'ghost' | 'danger';
  size?: 'sm' | 'md' | 'lg';
  isLoading?: boolean;
  leftIcon?: React.ReactNode;
  rightIcon?: React.ReactNode;
}

export const Button: React.FC<ButtonProps> = ({
  children,
  variant = 'primary',
  size = 'md',
  isLoading = false,
  leftIcon,
  rightIcon,
  disabled,
  className = '',
  ...props
}) => {
  const baseStyles = `
    relative inline-flex items-center justify-center gap-2
    font-display font-semibold transition-all duration-200
    focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--color-accent)] focus-visible:ring-offset-2 focus-visible:ring-offset-[var(--color-bg-primary)]
    disabled:opacity-50 disabled:cursor-not-allowed disabled:pointer-events-none
    overflow-hidden
  `;

  const variants = {
    primary: `
      bg-gradient-to-r from-[var(--color-accent-bright)] via-[var(--color-accent)] to-[var(--color-accent-muted)]
      text-[var(--color-bg-primary)]
      shadow-lg shadow-[var(--color-accent)]/20
      hover:shadow-xl hover:shadow-[var(--color-accent)]/30 hover:brightness-110
      active:scale-[0.98] active:shadow-md
      border border-[var(--color-accent-bright)]/20
    `,
    secondary: `
      bg-[var(--color-bg-surface)]/80 backdrop-blur-sm
      border border-[var(--color-border)]
      text-[var(--color-text-primary)]
      hover:bg-[var(--color-bg-hover)] hover:border-[var(--color-border-hover)]
      hover:shadow-lg hover:shadow-black/10
      active:scale-[0.98]
    `,
    ghost: `
      bg-transparent text-[var(--color-text-secondary)]
      hover:bg-[var(--color-bg-surface)] hover:text-[var(--color-text-primary)]
      border border-transparent hover:border-[var(--color-border)]
      active:scale-[0.98]
    `,
    danger: `
      bg-gradient-to-r from-red-500 to-red-600
      text-white font-semibold
      shadow-lg shadow-red-500/20
      hover:brightness-110 hover:shadow-xl hover:shadow-red-500/30
      active:scale-[0.98]
      border border-red-400/20
    `,
  };

  const sizes = {
    sm: 'px-3.5 py-2 text-xs rounded-lg',
    md: 'px-5 py-2.5 text-sm rounded-xl',
    lg: 'px-7 py-3.5 text-base rounded-xl',
  };

  return (
    <button
      className={`${baseStyles} ${variants[variant]} ${sizes[size]} ${className}`}
      disabled={disabled || isLoading}
      {...props}
    >
      {/* Shine effect for primary */}
      {variant === 'primary' && (
        <div className="absolute inset-0 opacity-0 hover:opacity-100 transition-opacity">
          <div className="absolute inset-0 -translate-x-full hover:translate-x-full transition-transform duration-700 bg-gradient-to-r from-transparent via-white/20 to-transparent" />
        </div>
      )}

      {isLoading ? (
        <svg
          className="animate-spin h-4 w-4"
          fill="none"
          viewBox="0 0 24 24"
        >
          <circle
            className="opacity-25"
            cx="12"
            cy="12"
            r="10"
            stroke="currentColor"
            strokeWidth="4"
          />
          <path
            className="opacity-75"
            fill="currentColor"
            d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z"
          />
        </svg>
      ) : (
        leftIcon && <span className="flex-shrink-0">{leftIcon}</span>
      )}
      <span className="relative">{children}</span>
      {!isLoading && rightIcon && <span className="flex-shrink-0">{rightIcon}</span>}
    </button>
  );
};
