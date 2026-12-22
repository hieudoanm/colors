'use client';

import { convert } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';

import type { Conversion } from '@/app/app/shared';
import { cssRgb, parseWasm } from '@/app/app/shared';
import { ColorField, CopyRow, Swatch } from './shared';

const fmt = (v: number, d = 2): string => v.toFixed(d);

export const ColorConverterTool: FC = () => {
  const [input, setInput] = useState('#be185d');

  const result = useMemo(
    () => parseWasm<Conversion>(convert(input.trim())),
    [input]
  );

  const rows = useMemo(() => {
    if (!result) return [];
    const { hsl, hcl, oklch, cmyk, hsv } = result;
    return [
      { label: 'HEX', value: result.hex },
      {
        label: 'RGB',
        value: `rgb(${result.rgb.r}, ${result.rgb.g}, ${result.rgb.b})`,
      },
      {
        label: 'HSL',
        value: `hsl(${fmt(hsl.h)}°, ${fmt(hsl.s)}%, ${fmt(hsl.l)}%)`,
      },
      {
        label: 'HSV',
        value: `hsv(${fmt(hsv.h)}°, ${fmt(hsv.s)}%, ${fmt(hsv.v)}%)`,
      },
      {
        label: 'HCL',
        value: `hcl(${fmt(hcl.h)}°, ${fmt(hcl.c)}, ${fmt(hcl.l)})`,
      },
      {
        label: 'OKLCH',
        value: `oklch(${fmt(oklch.l, 3)} ${fmt(oklch.c, 3)} ${fmt(oklch.h)}°)`,
      },
      {
        label: 'CMYK',
        value: `cmyk(${fmt(cmyk.c, 1)}%, ${fmt(cmyk.m, 1)}%, ${fmt(cmyk.y, 1)}%, ${fmt(cmyk.k, 1)}%)`,
      },
      { label: 'Luminance', value: fmt(result.luminance, 4) },
    ];
  }, [result]);

  return (
    <div className="space-y-5">
      <ColorField
        label="Colour"
        value={result?.hex ?? input}
        onChange={setInput}
      />
      {!result && (
        <div className="alert alert-error text-sm">
          Unrecognised colour: {input}
        </div>
      )}
      {result && (
        <div className="card border-base-300 bg-base-100 border">
          <div className="card-body gap-4">
            <div className="flex items-center gap-4">
              <Swatch hex={result.hex} rgb={result.rgb} />
              <div className="min-w-0 flex-1">
                <div className="font-mono text-lg font-bold">{result.hex}</div>
                <div className="text-base-content/60 font-mono text-sm">
                  {cssRgb(result.rgb)}
                </div>
              </div>
            </div>
            <div className="flex flex-col gap-2">
              {rows.map((row) => (
                <CopyRow
                  key={row.label}
                  label={row.label}
                  value={row.value}
                  swatch={result.hex}
                />
              ))}
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
