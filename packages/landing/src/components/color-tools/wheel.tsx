'use client';

import { convert } from '@open.colors/wasm';
import { useMemo, useState } from 'react';
import type { FC, MouseEvent } from 'react';

import type { Conversion } from '@/app/app/shared';
import { luminanceOf, parseWasm } from '@/app/app/shared';
import { ColorField, CopyRow, hslToHex, SectionLabel } from './shared';

const SIZE = 224;
const RING_WIDTH = 28;
const RING_MID = SIZE / 2 - RING_WIDTH / 2;

const normalize = (hue: number): number => ((hue % 360) + 360) % 360;

const wheelGradient =
  'conic-gradient(hsl(0 100% 50%), hsl(60 100% 50%), hsl(120 100% 50%), hsl(180 100% 50%), hsl(240 100% 50%), hsl(300 100% 50%), hsl(360 100% 50%))';

interface Marker {
  id: string;
  hue: number;
  active?: boolean;
}

const harmonyHues = (hue: number): { label: string; hues: number[] }[] => [
  { label: 'Complementary', hues: [normalize(hue + 180)] },
  {
    label: 'Split-complementary',
    hues: [normalize(hue + 150), normalize(hue + 210)],
  },
  { label: 'Analogous', hues: [normalize(hue - 30), normalize(hue + 30)] },
  { label: 'Triadic', hues: [normalize(hue + 120), normalize(hue + 240)] },
];

export const ColorWheelTool: FC = () => {
  const [base, setBase] = useState('#6366f1');
  const [hue, setHue] = useState(239);
  const [touched, setTouched] = useState(false);

  const baseConv = useMemo(() => parseWasm<Conversion>(convert(base)), [base]);

  const pick = (next: string) => {
    setBase(next);
    setTouched(false);
    const c = parseWasm<Conversion>(convert(next));
    if (c) setHue(Math.round(c.hsl.h));
  };

  const s = baseConv?.hsl.s ?? 84;
  const l = baseConv?.hsl.l ?? 67;

  const active = useMemo(
    () => (touched ? (hslToHex(hue, s, l) ?? base) : (baseConv?.hex ?? base)),
    [touched, hue, s, l, baseConv, base]
  );

  const activeConv = useMemo(
    () => parseWasm<Conversion>(convert(active)),
    [active]
  );

  const markers: Marker[] = useMemo(() => {
    const list: Marker[] = [{ id: 'active', hue, active: true }];
    for (const { label, hues } of harmonyHues(hue)) {
      for (const h of hues) list.push({ id: `${label}-${h}`, hue: h });
    }
    return list;
  }, [hue]);

  const markerHex = (m: Marker): string =>
    m.active ? active : (hslToHex(m.hue, 100, 50) ?? '#000000');

  const position = (angle: number): { left: number; top: number } => {
    const radians = (angle * Math.PI) / 180;
    return {
      left: SIZE / 2 + RING_MID * Math.sin(radians),
      top: SIZE / 2 - RING_MID * Math.cos(radians),
    };
  };

  const handleWheelClick = (event: MouseEvent<HTMLDivElement>): void => {
    const rect = event.currentTarget.getBoundingClientRect();
    const dx = event.clientX - (rect.left + rect.width / 2);
    const dy = event.clientY - (rect.top + rect.height / 2);
    const distance = Math.hypot(dx, dy);
    if (distance < SIZE / 2 - RING_WIDTH || distance > SIZE / 2) return;
    let angle = (Math.atan2(dx, -dy) * 180) / Math.PI;
    if (angle < 0) angle += 360;
    setHue(Math.round(angle));
    setTouched(true);
  };

  const textColor =
    activeConv && luminanceOf(activeConv.rgb) > 0.5 ? '#000' : '#fff';

  return (
    <div className="space-y-6">
      <ColorField
        label="Base colour"
        value={baseConv?.hex ?? base}
        onChange={pick}
      />
      <div className="flex flex-col items-start gap-6 md:flex-row">
        <div
          role="button"
          aria-label="Hue wheel"
          className="relative shrink-0 cursor-pointer rounded-full"
          style={{ width: SIZE, height: SIZE, background: wheelGradient }}
          onClick={handleWheelClick}>
          {markers.map((m) => {
            const { left, top } = position(m.hue);
            return (
              <span
                key={m.id}
                aria-label={`${m.id} at ${m.hue}°`}
                className="absolute h-3 w-3 rounded-full border-2 border-white shadow"
                style={{
                  left,
                  top,
                  transform: 'translate(-50%, -50%)',
                  backgroundColor: markerHex(m),
                  zIndex: 10,
                }}
              />
            );
          })}
          <div
            className="absolute flex items-center justify-center rounded-full border-2 border-white"
            style={{
              inset: RING_WIDTH,
              backgroundColor: active,
              color: textColor,
            }}>
            <span className="font-mono text-[10px] uppercase">{active}</span>
          </div>
        </div>
        <div className="flex w-full max-w-sm flex-col gap-5">
          <label className="flex items-center gap-3 text-sm">
            <span className="text-base-content/50 w-16">Hue</span>
            <input
              type="range"
              min={0}
              max={360}
              value={hue}
              aria-label="Hue"
              onChange={(event) => {
                setHue(Number(event.target.value));
                setTouched(true);
              }}
              className="range range-primary range-xs flex-1"
            />
            <span className="text-base-content font-mono text-xs">{hue}°</span>
          </label>
          <SectionLabel>Harmonies</SectionLabel>
          <div className="flex flex-col gap-3">
            {harmonyHues(hue).map(({ label, hues }) => (
              <div key={label} className="flex items-center gap-3">
                <span className="text-base-content/50 w-40 text-xs">
                  {label}
                </span>
                <div className="flex gap-2">
                  {hues.map((h) => {
                    const hex = hslToHex(h, 100, 50) ?? '#000';
                    return (
                      <button
                        key={h}
                        type="button"
                        aria-label={`${label} ${h}°`}
                        className="border-base-300 h-8 w-8 rounded-full border"
                        style={{ backgroundColor: hex }}
                        onClick={() => {
                          setHue(h);
                          setTouched(true);
                        }}
                      />
                    );
                  })}
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>
      <CopyRow label="Active" value={active} swatch={active} />
      <CopyRow
        label="HSL"
        value={`hsl(${Math.round(hue)}, ${Math.round(s)}%, ${Math.round(l)}%)`}
        swatch={active}
      />
    </div>
  );
};
