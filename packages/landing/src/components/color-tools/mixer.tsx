'use client';

import { convert, mix } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';

import type { Conversion, SwatchColor } from '@/app/app/shared';
import { cssRgb, parseWasm } from '@/app/app/shared';
import { ColorField, CopyRow, SectionLabel, Slider, Swatch } from './shared';

export const ColorMixerTool: FC = () => {
  const [first, setFirst] = useState('#be185d');
  const [second, setSecond] = useState('#4338ca');
  const [weight, setWeight] = useState(50);

  const mixed = useMemo(
    () => parseWasm<SwatchColor>(mix(first, second, weight / 100)),
    [first, second, weight]
  );

  const conv = useMemo(
    () => (mixed ? parseWasm<Conversion>(convert(mixed.hex)) : null),
    [mixed]
  );

  return (
    <div className="space-y-5">
      <div className="flex flex-wrap items-end gap-6">
        <ColorField label="First" value={first} onChange={setFirst} />
        <ColorField label="Second" value={second} onChange={setSecond} />
      </div>
      <Slider
        label="Mix"
        value={weight}
        max={100}
        onChange={setWeight}
        format={(v) => `${v}%`}
      />
      {mixed && (
        <div className="card border-base-300 bg-base-100 border">
          <div className="card-body gap-4">
            <div className="flex items-center gap-4">
              <Swatch hex={mixed.hex} rgb={mixed.rgb} />
              <div className="min-w-0 flex-1">
                <div className="font-mono text-lg font-bold">{mixed.hex}</div>
                {conv && (
                  <div className="text-base-content/60 font-mono text-sm">
                    {cssRgb(conv.rgb)}
                  </div>
                )}
              </div>
            </div>
            <SectionLabel>Result</SectionLabel>
            <CopyRow label="HEX" value={mixed.hex} swatch={mixed.hex} />
            {conv && (
              <CopyRow
                label="RGB"
                value={`rgb(${conv.rgb.r}, ${conv.rgb.g}, ${conv.rgb.b})`}
                swatch={mixed.hex}
              />
            )}
          </div>
        </div>
      )}
    </div>
  );
};
