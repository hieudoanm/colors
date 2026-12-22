'use client';

import { tint_shade } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';

import type { SwatchColor } from '@/app/app/shared';
import { parseWasm } from '@/app/app/shared';
import { ColorField, SectionLabel, Swatch } from './shared';

const STEPS = [0, 0.2, 0.4, 0.6, 0.8, 1];

const Scale: FC<{
  label: string;
  kind: 'tint' | 'shade' | 'tone';
  base: string;
}> = ({ label, kind, base }) => {
  const colors = useMemo(
    () =>
      STEPS.map((w) =>
        parseWasm<SwatchColor>(tint_shade(base, kind, w))
      ).filter((c): c is SwatchColor => c !== null),
    [base, kind]
  );
  return (
    <div>
      <SectionLabel>{label}</SectionLabel>
      <div className="flex flex-wrap gap-3">
        {colors.map((c) => (
          <Swatch key={c.hex} hex={c.hex} rgb={c.rgb} />
        ))}
      </div>
    </div>
  );
};

export const TintShadeToneTool: FC = () => {
  const [base, setBase] = useState('#6366f1');
  return (
    <div className="space-y-6">
      <ColorField label="Base colour" value={base} onChange={setBase} />
      <Scale label="Tints (add white)" kind="tint" base={base} />
      <Scale label="Shades (add black)" kind="shade" base={base} />
      <Scale label="Tones (add gray)" kind="tone" base={base} />
    </div>
  );
};
