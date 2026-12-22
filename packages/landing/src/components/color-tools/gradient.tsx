'use client';

import { gradient } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC } from 'react';
import { PiCheck, PiCopy, PiPlus, PiX } from 'react-icons/pi';

import { copyText, parseWasm } from '@/app/app/shared';
import { ColorField, Slider } from './shared';

const MAX_STOPS = 3;

export const GradientTool: FC = () => {
  const [base, setBase] = useState('#6366f1');
  const [stops, setStops] = useState<string[]>(['#6366f1', '#ffffff']);
  const [angle, setAngle] = useState(135);
  const [radial, setRadial] = useState(false);
  const [copied, setCopied] = useState(false);

  const css = useMemo(
    () => parseWasm<string>(gradient(stops.join(','), angle, radial)) ?? '',
    [stops, angle, radial]
  );

  const updateStop = (index: number, hex: string) =>
    setStops(stops.map((s, i) => (i === index ? hex : s)));
  const addStop = () => setStops([...stops, '#888888']);
  const removeStop = (index: number) =>
    setStops(stops.filter((_, i) => i !== index));

  const copy = async () => {
    if (await copyText(css)) {
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1200);
    }
  };

  return (
    <div className="space-y-5">
      <div className="flex flex-wrap items-end gap-4">
        {stops.map((hex, index) => (
          <div key={index} className="flex flex-col gap-1">
            <span className="text-base-content/50 text-xs">
              Stop {index + 1}
            </span>
            <div className="flex items-center gap-2">
              <input
                type="color"
                aria-label={`Stop ${index + 1} color`}
                className="border-base-300 h-9 w-14 cursor-pointer rounded border"
                value={hex}
                onChange={(event) => updateStop(index, event.target.value)}
              />
              {stops.length > 2 && (
                <button
                  type="button"
                  aria-label={`Remove stop ${index + 1}`}
                  className="btn btn-ghost btn-xs text-base-content/40"
                  onClick={() => removeStop(index)}>
                  <PiX className="h-3.5 w-3.5" />
                </button>
              )}
            </div>
          </div>
        ))}
        {stops.length < MAX_STOPS && (
          <button
            type="button"
            className="btn btn-ghost btn-sm text-base-content/50"
            onClick={addStop}>
            <PiPlus className="h-4 w-4" />
            Add stop
          </button>
        )}
      </div>
      <div className="flex flex-wrap items-center gap-6">
        <div className="w-64">
          <Slider
            label="Angle"
            value={angle}
            max={360}
            onChange={setAngle}
            format={(v) => `${v}°`}
          />
        </div>
        <label className="flex cursor-pointer items-center gap-2 text-sm">
          <input
            type="checkbox"
            className="checkbox checkbox-sm"
            checked={radial}
            onChange={(event) => setRadial(event.target.checked)}
          />
          <span className="text-base-content/70">Radial</span>
        </label>
      </div>
      <div
        className="border-base-300 h-32 w-full rounded-xl border"
        style={{ background: css }}
        aria-label="Gradient preview"
      />
      <div className="flex items-start gap-3">
        <pre className="border-base-300 bg-base-100 flex-1 overflow-x-auto rounded-lg border p-4 font-mono text-xs leading-relaxed">
          <code>{css}</code>
        </pre>
        <button
          type="button"
          aria-label="Copy gradient CSS"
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
      <ColorField
        label="Swap base"
        value={base}
        onChange={(hex) => {
          setBase(hex);
          setStops([hex, '#ffffff']);
        }}
      />
    </div>
  );
};
