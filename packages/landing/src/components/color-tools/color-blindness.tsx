'use client';

import { blindness } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';

import type { BlindnessKind, SwatchColor } from '@/app/app/shared';
import { parseWasm } from '@/app/app/shared';
import { ColorField, SectionLabel, Swatch } from './shared';

const VARIANTS: { key: BlindnessKind; label: string; description: string }[] = [
  {
    key: 'protanopia',
    label: 'Protanopia (red-blind)',
    description: 'Lacks long-wavelength (red) cones. Red and green confuse.',
  },
  {
    key: 'deuteranopia',
    label: 'Deuteranopia (green-blind)',
    description:
      'Lacks medium-wavelength (green) cones. The most common red-green type.',
  },
  {
    key: 'tritanopia',
    label: 'Tritanopia (blue-blind)',
    description:
      'Lacks short-wavelength (blue) cones. Blue and yellow confuse.',
  },
];

export const ColorBlindnessTool: FC = () => {
  const [base, setBase] = useState('#dc2626');

  const simulated = useMemo(
    () =>
      VARIANTS.map(({ key }) => ({
        key,
        color: parseWasm<SwatchColor>(blindness(base, key)),
      })),
    [base]
  );

  return (
    <div className="space-y-6">
      <ColorField label="Colour" value={base} onChange={setBase} />
      <div>
        <SectionLabel>Original</SectionLabel>
        <div className="flex max-w-xs">
          <Swatch hex={base} />
        </div>
      </div>
      {VARIANTS.map(({ key, label, description }, i) => {
        const color = simulated[i]?.color;
        return (
          <div key={key}>
            <SectionLabel>{label}</SectionLabel>
            <p className="text-base-content/60 mb-2 text-xs">{description}</p>
            <div className="flex max-w-xs">
              {color ? (
                <Swatch hex={color.hex} rgb={color.rgb} />
              ) : (
                <span className="text-base-content/50 text-sm">—</span>
              )}
            </div>
          </div>
        );
      })}
    </div>
  );
};
