import init from '@colors/wasm';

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
  luminance: number;
}

export interface PaletteColor {
  hex: string;
  rgb: RgbParts;
}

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

export const copyText = async (text: string): Promise<boolean> => {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
};
