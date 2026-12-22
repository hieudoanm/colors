'use client';

import { composite } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';
import { PiCheck, PiCopy } from 'react-icons/pi';

import type { SwatchColor } from '@/app/app/shared';
import { parseWasm } from '@/app/app/shared';
import { ColorField, SectionLabel } from './shared';

const OPACITIES = [1, 0.75, 0.5, 0.25, 0.1];
const BACKGROUNDS = [
  { label: 'On white', hex: '#ffffff' },
  { label: 'On black', hex: '#000000' },
];

export const OpacityTool: FC = () => {
  const [base, setBase] = useState('#dc2626');
  const [copied, setCopied] = useState<string | null>(null);

  const copy = async (hex: string) => {
    await navigator.clipboard.writeText(hex);
    setCopied(hex);
    window.setTimeout(() => setCopied(null), 1200);
  };

  const cells = useMemo(
    () =>
      BACKGROUNDS.flatMap(({ label, hex }) =>
        OPACITIES.map((opacity) => ({
          label,
          background: hex,
          opacity,
          result: parseWasm<SwatchColor>(composite(base, hex, opacity)),
        }))
      ),
    [base]
  );

  return (
    <div className="space-y-6">
      <ColorField label="Foreground" value={base} onChange={setBase} />
      {BACKGROUNDS.map(({ label, hex }) => (
        <div key={label}>
          <SectionLabel>{label}</SectionLabel>
          <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
            {cells
              .filter((c) => c.background === hex)
              .map(({ opacity, result }) => {
                if (!result) return null;
                const percentage = Math.round(opacity * 100);
                return (
                  <div
                    key={opacity}
                    className="border-base-300 flex items-center gap-3 overflow-hidden rounded-lg border">
                    <div
                      className="h-14 w-14 shrink-0"
                      style={{ backgroundColor: result.hex }}
                      aria-label={`${label} at ${percentage}%`}
                    />
                    <div className="flex min-w-0 flex-col">
                      <span className="text-base-content/50 font-mono text-[10px]">
                        {percentage}%
                      </span>
                      <code className="text-base-content truncate font-mono text-xs uppercase">
                        {result.hex}
                      </code>
                      <button
                        type="button"
                        aria-label={`Copy ${result.hex}`}
                        className="btn btn-ghost btn-xs mt-1 w-fit"
                        onClick={() => copy(result.hex)}>
                        {copied === result.hex ? (
                          <PiCheck className="text-success h-3.5 w-3.5" />
                        ) : (
                          <PiCopy className="text-base-content/50 h-3.5 w-3.5" />
                        )}
                      </button>
                    </div>
                  </div>
                );
              })}
          </div>
        </div>
      ))}
    </div>
  );
};
