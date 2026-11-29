'use client';

import {
  convert,
  figma_closest,
  figma_palette,
  figma_palette_names,
  palette,
  random,
} from '@colors/wasm';
import { useEffect, useMemo, useState } from 'react';
import type { FC } from 'react';
import {
  PiArrowsLeftRight,
  PiCopy,
  PiPaintBrush,
  PiPalette,
  PiShuffle,
  PiFigmaLogo,
} from 'react-icons/pi';

import type {
  ClosestColor,
  Conversion,
  NamedPalette,
  PaletteColor,
} from '../shared';
import { copyText, cssRgb, ensureWasm, errorMessage } from '../shared';

type Tab = 'convert' | 'palette' | 'random' | 'figma';

const TABS: { id: Tab; label: string; icon: typeof PiPalette }[] = [
  { id: 'convert', label: 'Convert', icon: PiArrowsLeftRight },
  { id: 'palette', label: 'Palette', icon: PiPalette },
  { id: 'random', label: 'Random', icon: PiShuffle },
  { id: 'figma', label: 'Figma', icon: PiFigmaLogo },
];

const PALETTE_STYLES = ['mono', 'analogous', 'triadic', 'complementary'];

const Swatch: FC<{ color: PaletteColor | Conversion }> = ({ color }) => (
  <div
    className="border-base-300 h-14 w-14 shrink-0 rounded-lg border"
    style={{ backgroundColor: color.hex }}
    aria-hidden="true"
  />
);

const CopyButton: FC<{ text: string; label?: string }> = ({
  text,
  label = 'Copy',
}) => {
  const [copied, setCopied] = useState(false);
  return (
    <button
      type="button"
      className="btn btn-ghost btn-xs"
      onClick={async () => {
        if (await copyText(text)) {
          setCopied(true);
          window.setTimeout(() => setCopied(false), 1200);
        }
      }}>
      {copied ? 'Copied' : label}
      <PiCopy className="h-3.5 w-3.5" />
    </button>
  );
};

const Converter: FC = () => {
  const [tab, setTab] = useState<Tab>('convert');
  const [wasmState, setWasmState] = useState<'loading' | 'ready' | 'error'>(
    'loading'
  );
  const [wasmError, setWasmError] = useState('');

  useEffect(() => {
    ensureWasm()
      .then(() => setWasmState('ready'))
      .catch((e) => {
        setWasmError(errorMessage(e));
        setWasmState('error');
      });
  }, []);

  if (wasmState === 'error') {
    return (
      <main className="mx-auto w-full max-w-3xl px-5 py-16">
        <div className="alert alert-error">
          Failed to load the WebAssembly engine: {wasmError}
        </div>
      </main>
    );
  }

  const ready = wasmState === 'ready';

  return (
    <main className="mx-auto w-full max-w-5xl px-5 py-12">
      <div className="mb-8">
        <p className="text-primary text-sm font-semibold tracking-wide uppercase">
          Browser app
        </p>
        <h1 className="text-base-content m-0 mt-2 text-3xl font-bold tracking-tight text-balance md:text-4xl">
          Color tools.
        </h1>
        <p className="text-base-content/60 mt-3 max-w-2xl">
          Powered by <code>colors-core</code> compiled to WebAssembly — the same
          engine as the CLI. Everything runs locally.
        </p>
      </div>

      <div role="tablist" className="tabs tabs-box mb-6">
        {TABS.map((t) => (
          <button
            key={t.id}
            role="tab"
            className={`tab gap-2 ${tab === t.id ? 'tab-active' : ''}`}
            onClick={() => setTab(t.id)}>
            <t.icon className="h-4 w-4" />
            {t.label}
          </button>
        ))}
      </div>

      {!ready ? (
        <div className="flex items-center gap-3 text-sm">
          <span className="loading loading-spinner loading-sm" />
          Loading WebAssembly engine…
        </div>
      ) : tab === 'convert' ? (
        <ConvertTab />
      ) : tab === 'palette' ? (
        <PaletteTab />
      ) : tab === 'random' ? (
        <RandomTab />
      ) : (
        <FigmaTab />
      )}
    </main>
  );
};

/* ------------------------------ Convert ------------------------------ */

const ConvertTab: FC = () => {
  const [input, setInput] = useState('#be185d');

  const { result, error } = useMemo(() => {
    const trimmed = input.trim();
    if (!trimmed) return { result: null, error: '' };
    const c = convert(trimmed) as Conversion | null;
    if (c === null)
      return { result: null, error: `unrecognised colour: ${trimmed}` };
    return { result: c, error: '' };
  }, [input]);

  const rows = useMemo(() => {
    if (!result) return [];
    const { hsl, hcl, oklch, cmyk } = result;
    return [
      { label: 'HEX', value: result.hex },
      {
        label: 'RGB',
        value: `rgb(${result.rgb.r}, ${result.rgb.g}, ${result.rgb.b})`,
      },
      {
        label: 'HSL',
        value: `h=${hsl.h.toFixed(2)}°, s=${hsl.s.toFixed(2)}%, l=${hsl.l.toFixed(2)}%`,
      },
      {
        label: 'HCL',
        value: `h=${hcl.h.toFixed(2)}°, c=${hcl.c.toFixed(2)}, l=${hcl.l.toFixed(2)}`,
      },
      {
        label: 'OKLCH',
        value: `L=${oklch.l.toFixed(3)}, C=${oklch.c.toFixed(3)}, H=${oklch.h.toFixed(2)}°`,
      },
      {
        label: 'CMYK',
        value: `C=${cmyk.c.toFixed(1)}%, M=${cmyk.m.toFixed(1)}%, Y=${cmyk.y.toFixed(1)}%, K=${cmyk.k.toFixed(1)}%`,
      },
      { label: 'Luminance', value: result.luminance.toFixed(4) },
    ];
  }, [result]);

  return (
    <div className="space-y-6">
      <div className="join w-full">
        <input
          className="input input-bordered join-item w-full font-mono"
          value={input}
          onChange={(e) => setInput(e.target.value)}
          placeholder="#be185d, rgb(190,24,93), hsl(335,78%,42%), oklch(…)"
          aria-label="Colour input"
          spellCheck={false}
        />
        <button
          className="btn join-item"
          onClick={() => setInput('#be185d')}
          title="Reset">
          Reset
        </button>
      </div>
      <p className="text-base-content/50 -mt-4 text-xs">
        Accepts <code>#hex</code>, <code>rgb()</code>, <code>hsl()</code>,{' '}
        <code>hcl()</code>, <code>oklch()</code>, <code>cmyk()</code> and colour
        names.
      </p>

      {error && <div className="alert alert-error text-sm">{error}</div>}

      {result && (
        <div className="card border-base-300 bg-base-100 border">
          <div className="card-body gap-4">
            <div className="flex items-center gap-4">
              <Swatch color={result} />
              <div className="min-w-0 flex-1">
                <div className="font-mono text-lg font-bold">{result.hex}</div>
                <div className="text-base-content/60 font-mono text-sm">
                  {cssRgb(result.rgb)}
                </div>
              </div>
              <CopyButton text={result.hex} />
            </div>
            <dl className="divide-base-300 divide-y">
              {rows.map((row) => (
                <div
                  key={row.label}
                  className="flex items-center justify-between gap-4 py-2">
                  <dt className="text-base-content/60 w-24 shrink-0 text-sm font-semibold">
                    {row.label}
                  </dt>
                  <dd className="font-mono text-sm break-all">{row.value}</dd>
                  <CopyButton text={row.value} label="" />
                </div>
              ))}
            </dl>
          </div>
        </div>
      )}
    </div>
  );
};

/* ------------------------------ Palette ------------------------------ */

const PaletteTab: FC = () => {
  const [input, setInput] = useState('#be185d');
  const [style, setStyle] = useState('analogous');
  const [steps, setSteps] = useState(7);

  const { colors, error } = useMemo(() => {
    const trimmed = input.trim();
    if (!trimmed) return { colors: null, error: '' };
    const out = palette(trimmed, style, steps) as PaletteColor[] | null;
    return out === null
      ? { colors: null, error: `unrecognised colour or style: ${trimmed}` }
      : { colors: out, error: '' };
  }, [input, style, steps]);

  return (
    <div className="space-y-6">
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-[1fr_auto_auto]">
        <input
          className="input input-bordered w-full font-mono"
          value={input}
          onChange={(e) => setInput(e.target.value)}
          placeholder="#be185d"
          aria-label="Base colour"
          spellCheck={false}
        />
        <select
          className="select select-bordered"
          value={style}
          onChange={(e) => setStyle(e.target.value)}
          aria-label="Palette style">
          {PALETTE_STYLES.map((s) => (
            <option key={s} value={s}>
              {s}
            </option>
          ))}
        </select>
        <input
          type="number"
          className="input input-bordered w-24"
          value={steps}
          min={2}
          max={24}
          onChange={(e) => setSteps(Math.max(2, Number(e.target.value) || 2))}
          aria-label="Number of steps"
        />
      </div>

      {error && <div className="alert alert-error text-sm">{error}</div>}

      {colors && (
        <div className="space-y-3">
          <div className="border-base-300 flex h-16 overflow-hidden rounded-lg border">
            {colors.map((c, i) => (
              <div
                key={i}
                className="group relative flex-1"
                style={{ backgroundColor: c.hex }}
                title={`${c.hex} — ${cssRgb(c.rgb)}`}>
                <button
                  type="button"
                  className="absolute inset-0 flex items-end justify-center pb-1 opacity-0 transition-opacity group-hover:opacity-100"
                  onClick={() => copyText(c.hex)}
                  aria-label={`Copy ${c.hex}`}>
                  <span className="rounded bg-black/60 px-1.5 py-0.5 font-mono text-[10px] text-white">
                    {c.hex}
                  </span>
                </button>
              </div>
            ))}
          </div>
          <div className="grid grid-cols-2 gap-2 sm:grid-cols-4 lg:grid-cols-7">
            {colors.map((c, i) => (
              <div
                key={i}
                className="border-base-300 bg-base-100 flex items-center gap-2 rounded-lg border p-2">
                <div
                  className="border-base-300 h-8 w-8 shrink-0 rounded border"
                  style={{ backgroundColor: c.hex }}
                />
                <div className="min-w-0">
                  <div className="truncate font-mono text-xs font-bold">
                    {c.hex}
                  </div>
                  <div className="text-base-content/50 truncate font-mono text-[10px]">
                    {cssRgb(c.rgb)}
                  </div>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
};

/* ------------------------------ Random ------------------------------ */

const RandomTab: FC = () => {
  const [count, setCount] = useState(8);
  const [seed, setSeed] = useState('');
  const [roll, setRoll] = useState(0);

  const colors = useMemo(() => {
    void roll;
    let seedBig = BigInt(-1);
    const trimmed = seed.trim();
    if (trimmed !== '') {
      try {
        seedBig = BigInt(trimmed);
      } catch {
        seedBig = BigInt(-1);
      }
    }
    return random(count, seedBig) as PaletteColor[];
  }, [count, seed, roll]);

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center gap-3">
        <label className="flex items-center gap-2 text-sm">
          Count
          <input
            type="number"
            className="input input-bordered w-24"
            value={count}
            min={1}
            max={64}
            onChange={(e) => setCount(Math.max(1, Number(e.target.value) || 1))}
          />
        </label>
        <label className="flex items-center gap-2 text-sm">
          Seed
          <input
            className="input input-bordered w-36 font-mono"
            value={seed}
            onChange={(e) => setSeed(e.target.value)}
            placeholder="random"
            spellCheck={false}
          />
        </label>
        <button
          className="btn btn-primary"
          onClick={() => setRoll((r) => r + 1)}>
          <PiShuffle className="h-4 w-4" />
          Shuffle
        </button>
      </div>

      {colors && (
        <div className="grid grid-cols-2 gap-3 sm:grid-cols-4 lg:grid-cols-8">
          {colors.map((c, i) => (
            <button
              key={i}
              type="button"
              className="border-base-300 bg-base-100 hover:border-primary/60 group rounded-xl border p-3 text-left transition-colors"
              onClick={() => copyText(c.hex)}
              title={`${c.hex} — ${cssRgb(c.rgb)}`}>
              <div
                className="border-base-300 mb-2 h-16 w-full rounded-lg border"
                style={{ backgroundColor: c.hex }}
              />
              <div className="truncate font-mono text-xs font-bold">
                {c.hex}
              </div>
            </button>
          ))}
        </div>
      )}
    </div>
  );
};

/* ------------------------------- Figma ------------------------------ */

const FigmaTab: FC = () => {
  const [names] = useState<string[]>(() => figma_palette_names() as string[]);
  const [paletteName, setPaletteName] = useState('');
  const [hexInput, setHexInput] = useState('#be185d');

  const paletteResult = useMemo(
    () =>
      paletteName ? (figma_palette(paletteName) as NamedPalette | null) : null,
    [paletteName]
  );

  const closest = useMemo(() => {
    const trimmed = hexInput.trim();
    return trimmed.startsWith('#')
      ? (figma_closest(trimmed) as ClosestColor | null)
      : null;
  }, [hexInput]);

  return (
    <div className="grid grid-cols-1 gap-8 lg:grid-cols-2">
      <div className="space-y-4">
        <h2 className="text-base-content m-0 flex items-center gap-2 text-lg font-bold">
          <PiFigmaLogo className="text-primary h-5 w-5" />
          Palette lookup
        </h2>
        <select
          className="select select-bordered w-full"
          value={paletteName}
          onChange={(e) => setPaletteName(e.target.value)}
          aria-label="Figma palette">
          <option value="">Choose a palette…</option>
          {names.map((n) => (
            <option key={n} value={n}>
              {n}
            </option>
          ))}
        </select>
        {paletteResult && (
          <div className="card border-base-300 bg-base-100 border">
            <div className="card-body gap-2 p-4">
              <div className="flex items-center justify-between">
                <h3 className="m-0 font-bold">{paletteResult.palette}</h3>
                <CopyButton text={paletteResult.palette} label="Copy name" />
              </div>
              <div className="border-base-300 flex h-10 overflow-hidden rounded-lg border">
                {paletteResult.colors.map((c, i) => (
                  <div
                    key={i}
                    className="flex-1"
                    style={{ backgroundColor: c.hex }}
                    title={`${c.name} ${c.hex}`}
                  />
                ))}
              </div>
              <ul className="max-h-72 space-y-1 overflow-y-auto">
                {paletteResult.colors.map((c) => (
                  <li
                    key={c.hex + c.name}
                    className="flex items-center gap-2 text-sm">
                    <span
                      className="border-base-300 h-4 w-4 shrink-0 rounded-sm border"
                      style={{ backgroundColor: c.hex }}
                    />
                    <span className="truncate">{c.name}</span>
                    <span className="text-base-content/50 ml-auto font-mono text-xs">
                      {c.hex}
                    </span>
                  </li>
                ))}
              </ul>
            </div>
          </div>
        )}
      </div>

      <div className="space-y-4">
        <h2 className="text-base-content m-0 flex items-center gap-2 text-lg font-bold">
          <PiPaintBrush className="text-primary h-5 w-5" />
          Closest colour
        </h2>
        <input
          className="input input-bordered w-full font-mono"
          value={hexInput}
          onChange={(e) => setHexInput(e.target.value)}
          placeholder="#be185d"
          aria-label="Hex colour"
          spellCheck={false}
        />
        {closest && (
          <div className="card border-base-300 bg-base-100 border">
            <div className="card-body gap-3 p-4">
              <div className="flex items-center gap-3">
                <span
                  className="border-base-300 h-12 w-12 rounded-lg border"
                  style={{ backgroundColor: closest.hex }}
                />
                <div>
                  <div className="font-bold">{closest.name}</div>
                  <div className="font-mono text-sm">
                    {closest.hex}
                    {closest.exact_match ? ' (exact)' : ''}
                  </div>
                </div>
              </div>
              <dl className="text-sm">
                <div className="flex justify-between">
                  <dt className="text-base-content/60">Distance</dt>
                  <dd className="font-mono">{closest.distance}</dd>
                </div>
                {closest.palettes.length > 0 && (
                  <div className="flex justify-between gap-4">
                    <dt className="text-base-content/60 shrink-0">
                      In palettes
                    </dt>
                    <dd className="text-right text-xs">
                      {closest.palettes.join(', ')}
                    </dd>
                  </div>
                )}
              </dl>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};

export default Converter;
