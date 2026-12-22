'use client';

import { random, random_palette, random_color } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';
import { PiShuffle } from 'react-icons/pi';

import type { PaletteColor, SwatchColor } from '@/app/app/shared';
import { cssRgb, parseWasm } from '@/app/app/shared';
import { SectionLabel, Swatch } from './shared';

export const RandomTool: FC = () => {
  const [roll, setRoll] = useState(0);
  const [count, setCount] = useState(8);
  const [seed, setSeed] = useState('');
  const [swatchRoll, setSwatchRoll] = useState(0);

  const single = useMemo(() => {
    void roll;
    return parseWasm<SwatchColor>(random_color(BigInt(-1)));
  }, [roll]);

  const palette = useMemo(() => {
    void roll;
    return parseWasm<SwatchColor[]>(random_palette(5, BigInt(-1))) ?? [];
  }, [roll]);

  const swatches = useMemo(() => {
    void swatchRoll;
    let seedBig = BigInt(-1);
    const trimmed = seed.trim();
    if (trimmed !== '') {
      try {
        seedBig = BigInt(trimmed);
      } catch {
        seedBig = BigInt(-1);
      }
    }
    return parseWasm<PaletteColor[]>(random(count, seedBig)) ?? [];
  }, [count, seed, swatchRoll]);

  return (
    <div className="space-y-8">
      <div>
        <SectionLabel>Random colour</SectionLabel>
        <div className="flex flex-wrap items-center gap-4">
          {single && <Swatch hex={single.hex} rgb={single.rgb} />}
          <button
            type="button"
            className="btn btn-primary"
            onClick={() => setRoll((r) => r + 1)}>
            <PiShuffle className="h-4 w-4" />
            Roll
          </button>
        </div>
      </div>
      <div>
        <div className="mb-2 flex items-center justify-between">
          <SectionLabel>Harmonious palette</SectionLabel>
          <button
            type="button"
            className="btn btn-ghost btn-sm"
            onClick={() => setRoll((r) => r + 1)}>
            <PiShuffle className="h-4 w-4" />
            Regenerate
          </button>
        </div>
        <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5">
          {palette.map((c) => (
            <Swatch key={c.hex} hex={c.hex} rgb={c.rgb} />
          ))}
        </div>
      </div>
      <div>
        <div className="mb-2 flex items-center justify-between">
          <SectionLabel>Random swatches</SectionLabel>
          <button
            type="button"
            className="btn btn-ghost btn-sm"
            onClick={() => setSwatchRoll((r) => r + 1)}>
            <PiShuffle className="h-4 w-4" />
            Shuffle
          </button>
        </div>
        <div className="mb-3 flex flex-wrap items-center gap-3">
          <label className="flex items-center gap-2 text-sm">
            Count
            <input
              type="number"
              className="input input-bordered w-24"
              value={count}
              min={1}
              max={64}
              onChange={(e) =>
                setCount(Math.max(1, Number(e.target.value) || 1))
              }
            />
          </label>
          <label className="flex items-center gap-2 text-sm">
            Seed
            <input
              className="input input-bordered w-36 font-mono"
              value={seed}
              onChange={(e) => setSeed(e.target.value)}
              placeholder="random"
              spellCheck={false}
            />
          </label>
        </div>
        <div className="grid grid-cols-2 gap-3 sm:grid-cols-4 lg:grid-cols-8">
          {swatches.map((c, i) => (
            <button
              key={i}
              type="button"
              className="border-base-300 bg-base-100 hover:border-primary/60 group rounded-xl border p-3 text-left transition-colors"
              onClick={() => navigator.clipboard.writeText(c.hex)}
              title={`${c.hex} — ${cssRgb(c.rgb)}`}>
              <div
                className="border-base-300 mb-2 h-16 w-full rounded-lg border"
                style={{ backgroundColor: c.hex }}
              />
              <div className="truncate font-mono text-xs font-bold">
                {c.hex}
              </div>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
};
