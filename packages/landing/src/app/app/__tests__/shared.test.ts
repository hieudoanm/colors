import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  contrastPasses,
  copyText,
  cssRgb,
  errorMessage,
  luminanceOf,
  parseWasm,
} from '../shared';

describe('errorMessage', () => {
  it('returns Error.message for Errors', () => {
    expect(errorMessage(new Error('boom'))).toBe('boom');
  });

  it('stringifies non-Error values', () => {
    expect(errorMessage('plain')).toBe('plain');
    expect(errorMessage(42)).toBe('42');
  });
});

describe('cssRgb', () => {
  it('formats an rgb() string', () => {
    expect(cssRgb({ r: 255, g: 0, b: 128 })).toBe('rgb(255, 0, 128)');
  });
});

describe('copyText', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('returns true when the clipboard write succeeds', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal('navigator', { clipboard: { writeText } });
    await expect(copyText('#fff')).resolves.toBe(true);
    expect(writeText).toHaveBeenCalledWith('#fff');
  });

  it('returns false when the clipboard is unavailable', async () => {
    vi.stubGlobal('navigator', {});
    await expect(copyText('#fff')).resolves.toBe(false);
  });
});

describe('contrastPasses', () => {
  it('applies WCAG thresholds', () => {
    expect(contrastPasses(21, 'AAA', false)).toBe(true);
    expect(contrastPasses(7, 'AAA', false)).toBe(true);
    expect(contrastPasses(6.9, 'AAA', false)).toBe(false);
    expect(contrastPasses(4.5, 'AA', false)).toBe(true);
    expect(contrastPasses(4.4, 'AA', false)).toBe(false);
    expect(contrastPasses(3, 'AA', true)).toBe(true);
    expect(contrastPasses(4.5, 'AAA', true)).toBe(true);
    expect(contrastPasses(4.4, 'AAA', true)).toBe(false);
  });
});

describe('luminanceOf', () => {
  it('is 1 for white and 0 for black', () => {
    expect(luminanceOf({ r: 255, g: 255, b: 255 })).toBeCloseTo(1, 5);
    expect(luminanceOf({ r: 0, g: 0, b: 0 })).toBe(0);
  });
});

describe('parseWasm', () => {
  it('parses JSON strings and rejects null', () => {
    expect(parseWasm('{"a":1}')).toEqual({ a: 1 });
    expect(parseWasm(null)).toBeNull();
    expect(parseWasm(undefined)).toBeNull();
  });
});
