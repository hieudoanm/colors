'use client';

import { kelvin, temperature } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';

import type { SwatchColor, TemperatureKind } from '@/app/app/shared';
import { parseWasm } from '@/app/app/shared';
import { ColorField, CopyRow, SectionLabel, Slider, Swatch } from './shared';

const CLASSIFICATIONS: Record<
  TemperatureKind,
  { label: string; badge: string; hint: string }
> = {
  warm: {
    label: 'Warm',
    badge: 'badge-warning',
    hint: 'Hues around red, orange and yellow (0°–60° or 330°–360°).',
  },
  cool: {
    label: 'Cool',
    badge: 'badge-info',
    hint: 'Hues around green, blue and violet (60°–330°).',
  },
  neutral: {
    label: 'Neutral',
    badge: 'badge-neutral',
    hint: 'Low-saturation colors read as neither strongly warm nor cool.',
  },
};

export const TemperatureTool: FC = () => {
  const [base, setBase] = useState('#f97316');
  const [kelvinValue, setKelvinValue] = useState(4000);

  const kind = useMemo(
    () =>
      (parseWasm<TemperatureKind>(temperature(base)) ??
        'neutral') as TemperatureKind,
    [base]
  );
  const info = CLASSIFICATIONS[kind];

  const kelvinColor = useMemo(
    () => parseWasm<SwatchColor>(kelvin(kelvinValue)),
    [kelvinValue]
  );

  return (
    <div className="space-y-6">
      <ColorField label="Colour" value={base} onChange={setBase} />
      <div className="flex flex-wrap items-center gap-3">
        <Swatch hex={base} />
        <span className={`badge ${info.badge}`}>{info.label}</span>
        <p className="text-base-content/70 text-xs">{info.hint}</p>
      </div>
      <SectionLabel>Kelvin → RGB</SectionLabel>
      <Slider
        label="Kelvin"
        value={kelvinValue}
        min={1000}
        max={10000}
        step={100}
        onChange={setKelvinValue}
        format={(v) => `${v}K`}
      />
      {kelvinColor && (
        <div
          className="border-base-300 h-24 w-full rounded-xl border"
          style={{ backgroundColor: kelvinColor.hex }}
          aria-label="Temperature preview"
        />
      )}
      {kelvinColor && (
        <>
          <CopyRow
            label="HEX"
            value={kelvinColor.hex}
            swatch={kelvinColor.hex}
          />
          <CopyRow
            label="KELVIN"
            value={`${kelvinValue}K`}
            swatch={kelvinColor.hex}
          />
        </>
      )}
    </div>
  );
};
