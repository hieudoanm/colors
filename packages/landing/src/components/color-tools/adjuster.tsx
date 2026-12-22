'use client';

import { convert } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';

import type { Conversion } from '@/app/app/shared';
import { parseWasm } from '@/app/app/shared';
import { ColorField, CopyRow, hslToHex, SectionLabel, Slider } from './shared';

export const ColorAdjusterTool: FC = () => {
  const [base, setBase] = useState('#6366f1');
  const [h, setH] = useState(239);
  const [s, setS] = useState(84);
  const [l, setL] = useState(67);
  const [touched, setTouched] = useState(false);

  const baseConv = useMemo(() => parseWasm<Conversion>(convert(base)), [base]);

  const hex = useMemo(() => {
    if (!touched) return baseConv?.hex ?? base;
    return hslToHex(h, s, l) ?? baseConv?.hex ?? base;
  }, [touched, h, s, l, baseConv, base]);

  const pick = (next: string) => {
    setBase(next);
    setTouched(false);
    const c = parseWasm<Conversion>(convert(next));
    if (c) {
      setH(Math.round(c.hsl.h));
      setS(Math.round(c.hsl.s));
      setL(Math.round(c.hsl.l));
    }
  };

  const update = (fn: (v: number) => void) => (v: number) => {
    fn(v);
    setTouched(true);
  };

  return (
    <div className="space-y-5">
      <ColorField
        label="Base colour"
        value={baseConv?.hex ?? base}
        onChange={pick}
      />
      <div
        className="border-base-300 h-24 w-full rounded-xl border"
        style={{ backgroundColor: hex }}
        aria-label="Adjusted color preview"
      />
      <div className="flex flex-col gap-3">
        <Slider
          label="Hue"
          value={h}
          max={360}
          onChange={update(setH)}
          format={(v) => `${v}°`}
        />
        <Slider
          label="Saturation"
          value={s}
          max={100}
          onChange={update(setS)}
          format={(v) => `${v}%`}
        />
        <Slider
          label="Lightness"
          value={l}
          max={100}
          onChange={update(setL)}
          format={(v) => `${v}%`}
        />
      </div>
      <SectionLabel>Result</SectionLabel>
      <CopyRow label="HEX" value={hex} swatch={hex} />
      <CopyRow label="HSL" value={`hsl(${h}, ${s}%, ${l}%)`} swatch={hex} />
    </div>
  );
};
