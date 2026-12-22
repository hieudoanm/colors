'use client';

import { convert, schemes } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';

import type {
  Conversion,
  Schemes as SchemesData,
  SwatchColor,
} from '@/app/app/shared';
import { parseWasm } from '@/app/app/shared';
import { ColorField, SectionLabel, Swatch } from './shared';

interface SchemeRow {
  label: string;
  colors: SwatchColor[];
}

export const ColorSchemesTool: FC = () => {
  const [base, setBase] = useState('#6366f1');

  const baseSwatch = useMemo(() => {
    const c = parseWasm<Conversion>(convert(base));
    return c ? { hex: c.hex, rgb: c.rgb } : null;
  }, [base]);

  const data = useMemo(() => parseWasm<SchemesData>(schemes(base)), [base]);

  const rows: SchemeRow[] = useMemo(() => {
    if (!data || !baseSwatch) return [];
    const b = baseSwatch;
    return [
      { label: 'Complementary', colors: [b, data.complement] },
      { label: 'Analogous', colors: [b, ...data.analogous] },
      { label: 'Triadic', colors: data.triadic },
      { label: 'Monochromatic', colors: data.monochromatic },
    ];
  }, [data, baseSwatch]);

  return (
    <div className="space-y-6">
      <ColorField
        label="Base colour"
        value={baseSwatch?.hex ?? base}
        onChange={setBase}
      />
      {rows.map(({ label, colors }) => (
        <div key={label}>
          <SectionLabel>{label}</SectionLabel>
          <div className="flex gap-3">
            {colors.map((c, i) => (
              <Swatch key={`${c.hex}-${i}`} hex={c.hex} rgb={c.rgb} />
            ))}
          </div>
        </div>
      ))}
    </div>
  );
};
