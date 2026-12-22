'use client';

import { palette } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';

import type { PaletteColor } from '@/app/app/shared';
import { copyText, cssRgb, parseWasm } from '@/app/app/shared';
import { SectionLabel } from './shared';

const PALETTE_STYLES = ['mono', 'analogous', 'triadic', 'complementary'];

export const PaletteTool: FC = () => {
  const [input, setInput] = useState('#be185d');
  const [style, setStyle] = useState('analogous');
  const [steps, setSteps] = useState(7);

  const colors = useMemo(
    () => parseWasm<PaletteColor[]>(palette(input.trim(), style, steps)),
    [input, style, steps]
  );

  return (
    <div className="space-y-6">
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-[1fr_auto_auto]">
        <input
          className="input input-bordered w-full font-mono"
          value={input}
          onChange={(e) => setInput(e.target.value)}
          placeholder="#be185d"
          aria-label="Base colour"
          spellCheck={false}
        />
        <select
          className="select select-bordered"
          value={style}
          onChange={(e) => setStyle(e.target.value)}
          aria-label="Palette style">
          {PALETTE_STYLES.map((s) => (
            <option key={s} value={s}>
              {s}
            </option>
          ))}
        </select>
        <input
          type="number"
          className="input input-bordered w-24"
          value={steps}
          min={2}
          max={24}
          onChange={(e) => setSteps(Math.max(2, Number(e.target.value) || 2))}
          aria-label="Number of steps"
        />
      </div>

      {colors && (
        <div className="space-y-4">
          <div className="border-base-300 flex h-16 overflow-hidden rounded-lg border">
            {colors.map((c, i) => (
              <div
                key={i}
                className="group relative flex-1"
                style={{ backgroundColor: c.hex }}
                title={`${c.hex} — ${cssRgb(c.rgb)}`}>
                <button
                  type="button"
                  className="absolute inset-0 flex items-end justify-center pb-1 opacity-0 transition-opacity group-hover:opacity-100"
                  onClick={() => copyText(c.hex)}
                  aria-label={`Copy ${c.hex}`}>
                  <span className="rounded bg-black/60 px-1.5 py-0.5 font-mono text-[10px] text-white">
                    {c.hex}
                  </span>
                </button>
              </div>
            ))}
          </div>
          <SectionLabel>Steps</SectionLabel>
          <div className="grid grid-cols-2 gap-2 sm:grid-cols-4 lg:grid-cols-7">
            {colors.map((c, i) => (
              <button
                key={i}
                type="button"
                className="border-base-300 bg-base-100 hover:border-primary/60 flex items-center gap-2 rounded-lg border p-2 text-left transition-colors"
                onClick={() => copyText(c.hex)}
                title={`${c.hex} — ${cssRgb(c.rgb)}`}>
                <div
                  className="border-base-300 h-8 w-8 shrink-0 rounded border"
                  style={{ backgroundColor: c.hex }}
                />
                <div className="min-w-0">
                  <div className="truncate font-mono text-xs font-bold">
                    {c.hex}
                  </div>
                  <div className="text-base-content/50 truncate font-mono text-[10px]">
                    {cssRgb(c.rgb)}
                  </div>
                </div>
              </button>
            ))}
          </div>
        </div>
      )}
    </div>
  );
};
