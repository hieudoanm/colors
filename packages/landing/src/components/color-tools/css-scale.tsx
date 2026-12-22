'use client';

import { shades_tints } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';
import { PiCheck, PiCopy } from 'react-icons/pi';

import type { SwatchColor } from '@/app/app/shared';
import { copyText, parseWasm } from '@/app/app/shared';
import { ColorField, SectionLabel, Slider } from './shared';

export const CssScaleTool: FC = () => {
  const [base, setBase] = useState('#6366f1');
  const [count, setCount] = useState(9);
  const [prefix, setPrefix] = useState('brand');
  const [copied, setCopied] = useState(false);

  const scale = useMemo(
    () => parseWasm<SwatchColor[]>(shades_tints(base, count)) ?? [],
    [base, count]
  );

  const css = useMemo(() => {
    const mid = (count - 1) / 2;
    return scale
      .map((c, index) => {
        const name =
          index < mid ? `shade-${mid - index}` : `tint-${index - mid}`;
        return `--color-${prefix}-${name}: ${c.hex};`;
      })
      .join('\n');
  }, [scale, count, prefix]);

  const copy = async () => {
    if (await copyText(css)) {
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1200);
    }
  };

  return (
    <div className="space-y-5">
      <ColorField label="Base colour" value={base} onChange={setBase} />
      <div className="flex flex-wrap items-end gap-6">
        <Slider
          label="Steps"
          value={count}
          min={5}
          max={13}
          step={2}
          onChange={setCount}
        />
        <label className="flex flex-col gap-1">
          <span className="text-base-content/50 text-xs">Prefix</span>
          <input
            type="text"
            aria-label="Variable prefix"
            className="input input-bordered input-sm w-32 font-mono"
            value={prefix}
            onChange={(event) => setPrefix(event.target.value)}
          />
        </label>
      </div>
      <SectionLabel>CSS custom properties</SectionLabel>
      <div className="flex items-start gap-3">
        <pre className="border-base-300 bg-base-100 flex-1 overflow-x-auto rounded-lg border p-4 font-mono text-xs leading-relaxed">
          <code>{css}</code>
        </pre>
        <button
          type="button"
          aria-label="Copy CSS"
          className="btn btn-primary btn-sm"
          onClick={copy}>
          {copied ? (
            <PiCheck className="text-success h-4 w-4" />
          ) : (
            <PiCopy className="h-4 w-4" />
          )}
          Copy
        </button>
      </div>
    </div>
  );
};
