import * as path from 'node:path';
import type { Conversion, RgbParts } from './types';

export interface PaletteColor {
  hex: string;
  rgb: RgbParts;
}

interface WasmRaw {
  convert(input: string): string | null;
  palette(input: string, style: string, steps: number): string | null;
  random(count: number, seed: bigint): string;
  figma_closest(hex: string): string | null;
  figma_palette(name: string): string | null;
  figma_palette_names(): string;
}

export interface WasmApi {
  convert(input: string): Conversion | null;
  palette(input: string, style: string, steps: number): PaletteColor[] | null;
  random(count: number, seed: bigint): PaletteColor[];
  figma_closest(hex: string): unknown;
  figma_palette(name: string): unknown;
  figma_palette_names(): string[];
}

const parse = <T>(raw: string | null): T | null =>
  raw === null ? null : (JSON.parse(raw) as T);

let cached: WasmApi | null = null;

export const loadWasm = (): WasmApi => {
  if (cached === null) {
    const wasmEntry = path.join(__dirname, '..', 'wasm', 'open_colors_wasm.js');
    // eslint-disable-next-line @typescript-eslint/no-require-imports
    const raw = require(wasmEntry) as WasmRaw;
    cached = {
      convert: (input) => parse<Conversion>(raw.convert(input)),
      palette: (input, style, steps) =>
        parse<PaletteColor[]>(raw.palette(input, style, steps)),
      random: (count, seed) =>
        JSON.parse(raw.random(count, seed)) as PaletteColor[],
      figma_closest: (hex) => parse(raw.figma_closest(hex)),
      figma_palette: (name) => parse(raw.figma_palette(name)),
      figma_palette_names: () =>
        JSON.parse(raw.figma_palette_names()) as string[],
    };
  }
  return cached;
};

export const convert = (input: string): Conversion | null =>
  loadWasm().convert(input);
