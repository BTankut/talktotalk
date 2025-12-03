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
    font-medium transition-all duration-200
    focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--color-accent)] focus-visible:ring-offset-2 focus-visible:ring-offset-[var(--color-bg-primary)]
    disabled:opacity-50 disabled:cursor-not-allowed disabled:pointer-events-none
  `;

  const variants = {
    primary: `
      bg-gradient-to-r from-[var(--color-accent)] to-[var(--color-accent-muted)]
      text-[var(--color-bg-primary)] font-semibold
      hover:shadow-[var(--glow-md)] hover:brightness-110
      active:scale-[0.98]
    `,
    secondary: `
      bg-[var(--color-bg-surface)] border border-[var(--color-border)]
      text-[var(--color-text-primary)]
      hover:bg-[var(--color-bg-hover)] hover:border-[var(--color-border-hover)]
      active:scale-[0.98]
    `,
    ghost: `
      bg-transparent text-[var(--color-text-secondary)]
      hover:bg-[var(--color-bg-surface)] hover:text-[var(--color-text-primary)]
      active:scale-[0.98]
    `,
    danger: `
      bg-[var(--color-error)] text-white
      hover:brightness-110 hover:shadow-[0_0_20px_rgba(239,68,68,0.3)]
      active:scale-[0.98]
    `,
  };

  const sizes = {
    sm: 'px-3 py-1.5 text-xs rounded-md',
    md: 'px-4 py-2 text-sm rounded-lg',
    lg: 'px-6 py-3 text-base rounded-xl',
  };

  return (
    <button
      className={`${baseStyles} ${variants[variant]} ${sizes[size]} ${className}`}
      disabled={disabled || isLoading}
      {...props}
    >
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
        leftIcon
      )}
      {children}
      {!isLoading && rightIcon}
    </button>
  );
};
