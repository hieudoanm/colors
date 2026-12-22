'use client';

import {
  figma_closest,
  figma_palette,
  figma_palette_names,
} from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';
import { PiFigmaLogo, PiPaintBrush } from 'react-icons/pi';

import type { ClosestColor, NamedPalette } from '@/app/app/shared';
import { parseWasm } from '@/app/app/shared';
import { CopyButton } from './shared';

export const FigmaTool: FC = () => {
  const [names] = useState<string[]>(
    () => JSON.parse(figma_palette_names() as unknown as string) as string[]
  );
  const [paletteName, setPaletteName] = useState('');
  const [hexInput, setHexInput] = useState('#be185d');

  const paletteResult = useMemo(
    () =>
      paletteName ? parseWasm<NamedPalette>(figma_palette(paletteName)) : null,
    [paletteName]
  );

  const closest = useMemo(() => {
    const trimmed = hexInput.trim();
    return trimmed.startsWith('#')
      ? parseWasm<ClosestColor>(figma_closest(trimmed))
      : null;
  }, [hexInput]);

  return (
    <div className="grid grid-cols-1 gap-8 lg:grid-cols-2">
      <div className="space-y-4">
        <h2 className="text-base-content m-0 flex items-center gap-2 text-lg font-bold">
          <PiFigmaLogo className="text-primary h-5 w-5" />
          Palette lookup
        </h2>
        <select
          className="select select-bordered w-full"
          value={paletteName}
          onChange={(e) => setPaletteName(e.target.value)}
          aria-label="Figma palette">
          <option value="">Choose a palette…</option>
          {names.map((n) => (
            <option key={n} value={n}>
              {n}
            </option>
          ))}
        </select>
        {paletteResult && (
          <div className="card border-base-300 bg-base-100 border">
            <div className="card-body gap-2 p-4">
              <div className="flex items-center justify-between">
                <h3 className="m-0 font-bold">{paletteResult.palette}</h3>
                <CopyButton text={paletteResult.palette} label="Copy name" />
              </div>
              <div className="border-base-300 flex h-10 overflow-hidden rounded-lg border">
                {paletteResult.colors.map((c, i) => (
                  <div
                    key={i}
                    className="flex-1"
                    style={{ backgroundColor: c.hex }}
                    title={`${c.name} ${c.hex}`}
                  />
                ))}
              </div>
              <ul className="max-h-72 space-y-1 overflow-y-auto">
                {paletteResult.colors.map((c) => (
                  <li
                    key={c.hex + c.name}
                    className="flex items-center gap-2 text-sm">
                    <span
                      className="border-base-300 h-4 w-4 shrink-0 rounded-sm border"
                      style={{ backgroundColor: c.hex }}
                    />
                    <span className="truncate">{c.name}</span>
                    <span className="text-base-content/50 ml-auto font-mono text-xs">
                      {c.hex}
                    </span>
                  </li>
                ))}
              </ul>
            </div>
          </div>
        )}
      </div>

      <div className="space-y-4">
        <h2 className="text-base-content m-0 flex items-center gap-2 text-lg font-bold">
          <PiPaintBrush className="text-primary h-5 w-5" />
          Closest colour
        </h2>
        <input
          className="input input-bordered w-full font-mono"
          value={hexInput}
          onChange={(e) => setHexInput(e.target.value)}
          placeholder="#be185d"
          aria-label="Hex colour"
          spellCheck={false}
        />
        {closest && (
          <div className="card border-base-300 bg-base-100 border">
            <div className="card-body gap-3 p-4">
              <div className="flex items-center gap-3">
                <span
                  className="border-base-300 h-12 w-12 rounded-lg border"
                  style={{ backgroundColor: closest.hex }}
                />
                <div>
                  <div className="font-bold">{closest.name}</div>
                  <div className="font-mono text-sm">
                    {closest.hex}
                    {closest.exact_match ? ' (exact)' : ''}
                  </div>
                </div>
              </div>
              <dl className="text-sm">
                <div className="flex justify-between">
                  <dt className="text-base-content/60">Distance</dt>
                  <dd className="font-mono">{closest.distance}</dd>
                </div>
                {closest.palettes.length > 0 && (
                  <div className="flex justify-between gap-4">
                    <dt className="text-base-content/60 shrink-0">
                      In palettes
                    </dt>
                    <dd className="text-right text-xs">
                      {closest.palettes.join(', ')}
                    </dd>
                  </div>
                )}
              </dl>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};
