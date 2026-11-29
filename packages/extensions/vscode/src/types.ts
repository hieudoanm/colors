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
