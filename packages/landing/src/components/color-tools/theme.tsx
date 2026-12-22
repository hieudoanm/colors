'use client';

import { useEffect, useState } from 'react';
import type { FC } from 'react';
import { PiCheck, PiCopy } from 'react-icons/pi';

import { copyText } from '@/app/app/shared';

interface ThemeSwatch {
  key: string;
  label: string;
  value: string;
}

const THEME_SWATCH_DEFS: { key: string; label: string }[] = [
  { key: 'primary', label: 'Primary' },
  { key: 'primary-content', label: 'Primary Content' },
  { key: 'secondary', label: 'Secondary' },
  { key: 'secondary-content', label: 'Secondary Content' },
  { key: 'accent', label: 'Accent' },
  { key: 'accent-content', label: 'Accent Content' },
  { key: 'neutral', label: 'Neutral' },
  { key: 'neutral-content', label: 'Neutral Content' },
  { key: 'base-100', label: 'Base 100' },
  { key: 'base-200', label: 'Base 200' },
  { key: 'base-300', label: 'Base 300' },
  { key: 'base-content', label: 'Base Content' },
  { key: 'info', label: 'Info' },
  { key: 'info-content', label: 'Info Content' },
  { key: 'success', label: 'Success' },
  { key: 'success-content', label: 'Success Content' },
  { key: 'warning', label: 'Warning' },
  { key: 'warning-content', label: 'Warning Content' },
  { key: 'error', label: 'Error' },
  { key: 'error-content', label: 'Error Content' },
];

const FALLBACK: Record<string, string> = {
  'open-colors-dark': '#818cf8',
  'open-colors-light': '#6366f1',
};

const useThemeColors = (): ThemeSwatch[] => {
  const [swatches, setSwatches] = useState<ThemeSwatch[]>([]);

  useEffect(() => {
    const read = () => {
      const computed = getComputedStyle(document.documentElement);
      setSwatches(
        THEME_SWATCH_DEFS.map(({ key, label }) => {
          const theme = document.documentElement.dataset.theme ?? '';
          const value =
            computed.getPropertyValue(`--color-${key}`).trim() ||
            FALLBACK[theme] ||
            '#6366f1';
          return { key, label, value };
        })
      );
    };
    read();
    const observer = new MutationObserver(read);
    observer.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ['data-theme'],
    });
    return () => observer.disconnect();
  }, []);

  return swatches;
};

export const ThemeTool: FC = () => {
  const swatches = useThemeColors();
  const [copied, setCopied] = useState<string | null>(null);

  const copy = async (variable: string, value: string) => {
    await copyText(`${variable}: ${value}`);
    setCopied(variable);
    window.setTimeout(() => setCopied(null), 1200);
  };

  return (
    <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
      {swatches.map(({ key, label, value }) => {
        const variable = `--color-${key}`;
        return (
          <button
            key={key}
            type="button"
            aria-label={`Copy ${label}`}
            className="border-base-300 bg-base-100 hover:border-primary/60 overflow-hidden rounded-xl border text-left transition-colors"
            title={`Copy ${variable}`}
            onClick={() => copy(variable, value)}>
            <div
              className="h-16 w-full"
              style={{ backgroundColor: value }}
              aria-hidden="true"
            />
            <div className="flex items-center justify-between p-3">
              <div>
                <div className="text-base-content text-xs font-medium">
                  {label}
                </div>
                <div className="text-base-content/40 font-mono text-[10px] uppercase">
                  {value}
                </div>
              </div>
              {copied === variable ? (
                <PiCheck className="text-success h-4 w-4 shrink-0" />
              ) : (
                <PiCopy className="text-base-content/40 h-4 w-4 shrink-0" />
              )}
            </div>
          </button>
        );
      })}
    </div>
  );
};
