'use client';

import { shades_tints } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';
import { PiCheck, PiCopy } from 'react-icons/pi';

import type { SwatchColor } from '@/app/app/shared';
import { parseWasm } from '@/app/app/shared';
import { ColorField, SectionLabel, Slider } from './shared';

export const ShadesTintsTool: FC = () => {
  const [base, setBase] = useState('#6366f1');
  const [count, setCount] = useState(9);
  const [copied, setCopied] = useState<string | null>(null);

  const scale = useMemo(
    () => parseWasm<SwatchColor[]>(shades_tints(base, count)) ?? [],
    [base, count]
  );

  const copy = async (hex: string) => {
    await navigator.clipboard.writeText(hex);
    setCopied(hex);
    window.setTimeout(() => setCopied(null), 1200);
  };

  const mid = (count - 1) / 2;

  return (
    <div className="space-y-5">
      <ColorField label="Base colour" value={base} onChange={setBase} />
      <Slider
        label="Steps"
        value={count}
        min={5}
        max={13}
        step={2}
        onChange={setCount}
      />
      <SectionLabel>Shades &amp; tints</SectionLabel>
      <div className="flex flex-col gap-2">
        {scale.map((c, index) => {
          const label =
            index < mid
              ? `shade ${mid - index}`
              : index > mid
                ? `tint ${index - mid}`
                : 'base';
          return (
            <button
              key={`${index}-${c.hex}`}
              type="button"
              aria-label={`Copy ${c.hex}`}
              onClick={() => copy(c.hex)}
              className="border-base-300 hover:border-primary/60 flex items-center gap-3 overflow-hidden rounded-lg border transition-colors">
              <div
                className="h-10 w-16 shrink-0"
                style={{ backgroundColor: c.hex }}
              />
              <code className="text-base-content font-mono text-xs uppercase">
                {c.hex}
              </code>
              <span className="text-base-content/40 text-xs">{label}</span>
              <span className="mr-3 ml-auto">
                {copied === c.hex ? (
                  <PiCheck className="text-success h-4 w-4" />
                ) : (
                  <PiCopy className="text-base-content/40 h-4 w-4" />
                )}
              </span>
            </button>
          );
        })}
      </div>
    </div>
  );
};
