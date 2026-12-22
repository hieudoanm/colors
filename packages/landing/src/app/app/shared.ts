import init from '@open.colors/wasm';

export interface RgbParts {
  r: number;
  g: number;
  b: number;
}

export interface Conversion {
  input: string;
  hex: string;
  rgb: RgbParts;
  hsl: { h: number; s: number; l: number };
  hcl: { h: number; c: number; l: number };
  oklch: { l: number; c: number; h: number };
  cmyk: { c: number; m: number; y: number; k: number };
  hsv: { h: number; s: number; v: number };
  luminance: number;
}

export interface PaletteColor {
  hex: string;
  rgb: RgbParts;
}

export interface SwatchColor {
  hex: string;
  rgb: RgbParts;
}

export interface Schemes {
  complement: SwatchColor;
  analogous: SwatchColor[];
  triadic: SwatchColor[];
  monochromatic: SwatchColor[];
}

export type TemperatureKind = 'warm' | 'cool' | 'neutral';
export type BlindnessKind = 'protanopia' | 'deuteranopia' | 'tritanopia';

export const contrastPasses = (
  ratio: number,
  level: 'AA' | 'AAA',
  large: boolean
): boolean => {
  const threshold = level === 'AA' ? (large ? 3 : 4.5) : large ? 4.5 : 7;
  return ratio >= threshold;
};

export interface ClosestColor {
  name: string;
  hex: string;
  distance: number;
  exact_match: boolean;
  palettes: string[];
}

export interface NamedPalette {
  palette: string;
  colors: { name: string; hex: string }[];
}

let wasmReady: Promise<unknown> | null = null;
export const ensureWasm = (): Promise<unknown> => {
  if (!wasmReady) wasmReady = init();
  return wasmReady;
};

export const errorMessage = (error: unknown): string => {
  if (error instanceof Error) return error.message;
  return String(error);
};

export const cssRgb = (rgb: RgbParts): string =>
  `rgb(${rgb.r}, ${rgb.g}, ${rgb.b})`;

const linearChannel = (v: number): number => {
  const c = v / 255;
  return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
};

/** WCAG relative luminance of an sRGB triple (matches open-colors-core). */
export const luminanceOf = (rgb: RgbParts): number =>
  0.2126 * linearChannel(rgb.r) +
  0.7152 * linearChannel(rgb.g) +
  0.0722 * linearChannel(rgb.b);

export const copyText = async (text: string): Promise<boolean> => {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
};

export const parseWasm = <T>(raw: unknown): T | null =>
  raw === null || raw === undefined ? null : (JSON.parse(raw as string) as T);
