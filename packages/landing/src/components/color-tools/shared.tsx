'use client';

import { convert } from '@open.colors/wasm';
import { useEffect, useState } from 'react';
import type { FC, ReactNode } from 'react';
import { PiCheck, PiCopy } from 'react-icons/pi';

import type { Conversion, RgbParts } from '@/app/app/shared';
import {
  copyText,
  ensureWasm,
  errorMessage,
  parseWasm,
} from '@/app/app/shared';

export const WasmGate: FC<{ children: ReactNode }> = ({ children }) => {
  const [state, setState] = useState<'loading' | 'ready' | 'error'>('loading');
  const [error, setError] = useState('');

  useEffect(() => {
    ensureWasm()
      .then(() => setState('ready'))
      .catch((e) => {
        setError(errorMessage(e));
        setState('error');
      });
  }, []);

  if (state === 'error') {
    return (
      <div className="alert alert-error text-sm">
        Failed to load the WebAssembly engine: {error}
      </div>
    );
  }
  if (state !== 'ready') {
    return (
      <div className="flex items-center gap-3 text-sm">
        <span className="loading loading-spinner loading-sm" />
        Loading WebAssembly engine…
      </div>
    );
  }
  return <>{children}</>;
};

export const CopyButton: FC<{ text: string; label?: string }> = ({
  text,
  label = 'Copy',
}) => {
  const [copied, setCopied] = useState(false);
  return (
    <button
      type="button"
      className="btn btn-ghost btn-xs"
      aria-label={`Copy ${label}`}
      onClick={async () => {
        if (await copyText(text)) {
          setCopied(true);
          window.setTimeout(() => setCopied(false), 1200);
        }
      }}>
      {copied ? <PiCheck className="text-success h-3.5 w-3.5" /> : label}
      {!copied && <PiCopy className="h-3.5 w-3.5" />}
    </button>
  );
};

export const CopyRow: FC<{ label: string; value: string; swatch?: string }> = ({
  label,
  value,
  swatch,
}) => (
  <div className="flex items-center gap-3">
    <span className="text-base-content/50 w-14 shrink-0 text-xs font-semibold tracking-wide uppercase">
      {label}
    </span>
    {swatch && (
      <span
        className="border-base-300 h-5 w-5 shrink-0 rounded border"
        style={{ backgroundColor: swatch }}
        aria-hidden="true"
      />
    )}
    <code className="text-base-content flex-1 font-mono text-sm break-all">
      {value}
    </code>
    <CopyButton text={value} />
  </div>
);

export const Swatch: FC<{ hex: string; rgb?: RgbParts }> = ({ hex, rgb }) => (
  <button
    type="button"
    aria-label={`Copy ${hex}`}
    className="border-base-300 bg-base-100 hover:border-primary/60 group flex flex-1 flex-col overflow-hidden rounded-lg border text-left transition-colors"
    onClick={() => copyText(hex)}>
    <div
      className="h-16 w-full"
      style={{ backgroundColor: hex }}
      aria-hidden="true"
    />
    <div className="flex items-center justify-between px-2 py-1.5">
      <span className="text-base-content/70 font-mono text-[10px] uppercase">
        {hex}
      </span>
      {rgb && (
        <span className="text-base-content/40 font-mono text-[10px]">
          {rgb.r},{rgb.g},{rgb.b}
        </span>
      )}
    </div>
  </button>
);

export const ColorField: FC<{
  label: string;
  value: string;
  onChange: (hex: string) => void;
}> = ({ label, value, onChange }) => {
  const commit = (raw: string) => {
    const c = parseWasm<Conversion>(convert(raw.trim()));
    if (c) onChange(c.hex);
  };

  return (
    <label className="flex flex-col gap-1">
      <span className="text-base-content/50 text-xs">{label}</span>
      <div className="flex items-center gap-2">
        <input
          type="color"
          aria-label={`${label} color picker`}
          className="border-base-300 h-9 w-12 cursor-pointer rounded border"
          value={value}
          onChange={(event) => onChange(event.target.value)}
        />
        <input
          key={value}
          type="text"
          aria-label={`${label} value`}
          className="input input-bordered input-sm w-36 font-mono"
          defaultValue={value}
          spellCheck={false}
          onBlur={(event) => commit(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === 'Enter') event.currentTarget.blur();
          }}
        />
      </div>
    </label>
  );
};

export const Slider: FC<{
  label: string;
  value: number;
  min?: number;
  max: number;
  step?: number;
  format?: (v: number) => string;
  onChange: (v: number) => void;
}> = ({ label, value, min = 0, max, step = 1, format, onChange }) => (
  <label className="flex items-center gap-3 text-sm">
    <span className="text-base-content/50 w-20 shrink-0">{label}</span>
    <input
      type="range"
      min={min}
      max={max}
      step={step}
      value={value}
      aria-label={label}
      onChange={(event) => onChange(Number(event.target.value))}
      className="range range-primary range-xs flex-1"
    />
    <span className="text-base-content w-14 text-right font-mono text-xs">
      {format ? format(value) : value}
    </span>
  </label>
);

/** Convert an HSL triple to hex through the wasm engine (wasm must be ready). */
export const hslToHex = (h: number, s: number, l: number): string | null =>
  parseWasm<Conversion>(convert(`hsl(${h},${s}%,${l}%)`))?.hex ?? null;

export const SectionLabel: FC<{ children: ReactNode }> = ({ children }) => (
  <h3 className="text-base-content/50 mb-2 text-xs font-semibold tracking-wide uppercase">
    {children}
  </h3>
);
