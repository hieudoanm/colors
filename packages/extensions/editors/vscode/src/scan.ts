import { convert } from './wasm';
import type { Conversion } from './types';

export interface FoundColor {
  start: number;
  end: number;
  raw: string;
  conv: Conversion;
}

const COLOR_RE = /#[0-9a-fA-F]{3,8}\b|\b(?:rgb|hsl|hcl|oklch|cmyk)\([^)\n]*\)/g;

export const findColors = (
  text: string,
  convertFn: (input: string) => Conversion | null = convert
): FoundColor[] => {
  const found: FoundColor[] = [];
  for (const match of text.matchAll(COLOR_RE)) {
    const conv = convertFn(match[0]);
    if (conv !== null) {
      found.push({
        start: match.index,
        end: match.index + match[0].length,
        raw: match[0],
        conv,
      });
    }
  }
  return found;
};

export const colorAtOffset = (
  text: string,
  offset: number,
  convertFn: (input: string) => Conversion | null = convert
): FoundColor | null =>
  findColors(text, convertFn).find(
    (c) => offset >= c.start && offset <= c.end
  ) ?? null;
