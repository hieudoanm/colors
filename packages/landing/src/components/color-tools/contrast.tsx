'use client';

import { contrast } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';

import { contrastPasses } from '@/app/app/shared';
import { ColorField, SectionLabel } from './shared';

const CRITERIA: { level: 'AA' | 'AAA'; large: boolean }[] = [
  { level: 'AA', large: false },
  { level: 'AA', large: true },
  { level: 'AAA', large: false },
  { level: 'AAA', large: true },
];

export const ContrastTool: FC = () => {
  const [foreground, setForeground] = useState('#1f2937');
  const [background, setBackground] = useState('#ffffff');

  const ratio = useMemo(
    () => contrast(foreground, background),
    [foreground, background]
  );

  return (
    <div className="space-y-5">
      <div className="flex flex-wrap items-end gap-6">
        <ColorField
          label="Foreground"
          value={foreground}
          onChange={setForeground}
        />
        <ColorField
          label="Background"
          value={background}
          onChange={setBackground}
        />
        <div
          className="border-base-300 flex h-20 w-32 items-center justify-center rounded-xl border text-2xl"
          style={{ color: foreground, backgroundColor: background }}
          aria-label="Contrast preview">
          Aa
        </div>
      </div>
      <div className="flex flex-wrap items-center gap-8">
        <div className="flex flex-col items-center">
          <span className="text-base-content/50 text-xs">Contrast ratio</span>
          <span className="text-base-content font-mono text-3xl font-light">
            {ratio.toFixed(2)}:1
          </span>
        </div>
        <div className="flex flex-col gap-2">
          {CRITERIA.map(({ level, large }) => {
            const passes = contrastPasses(ratio, level, large);
            const label = `${level} ${large ? 'Large' : 'Normal'} text`;
            return (
              <div key={label} className="flex items-center gap-3">
                <span className="text-base-content/70 w-36 text-xs">
                  {label}
                </span>
                <span
                  className={`badge badge-sm ${passes ? 'badge-success' : 'badge-error'}`}>
                  {passes ? 'Pass' : 'Fail'}
                </span>
              </div>
            );
          })}
        </div>
      </div>
      <SectionLabel>WCAG 2.x</SectionLabel>
      <p className="text-base-content/60 max-w-2xl text-sm">
        AA needs 4.5:1 for normal text and 3:1 for large text; AAA needs 7:1 and
        4.5:1. The ratio is order-independent — swapping foreground and
        background gives the same result.
      </p>
    </div>
  );
};
