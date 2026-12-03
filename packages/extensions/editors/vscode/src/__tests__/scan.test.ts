import { describe, expect, it } from 'vitest';
import { colorAtOffset, findColors } from '../scan';
import { convert, loadWasm } from '../wasm';

describe('wasm engine', () => {
  it('converts hex to all spaces', () => {
    loadWasm();
    const c = convert('#be185d');
    expect(c).not.toBeNull();
    expect(c?.hex).toBe('#BE185D');
    expect(c?.rgb).toEqual({ r: 190, g: 24, b: 93 });
  });

  it('rejects invalid input', () => {
    expect(convert('not-a-color')).toBeNull();
  });
});

describe('findColors', () => {
  it('finds hex and function colours', () => {
    const text = 'a { color: #be185d; background: rgb(1, 2, 3); }';
    const found = findColors(text);
    expect(found).toHaveLength(2);
    expect(found[0].raw).toBe('#be185d');
    expect(found[1].raw).toBe('rgb(1, 2, 3)');
  });

  it('skips unparseable candidates', () => {
    const text = '#12345 hsl(1,2) #xyz';
    expect(findColors(text)).toHaveLength(0);
  });

  it('locates the colour at an offset', () => {
    const text = 'color: #be185d;';
    const found = colorAtOffset(text, text.indexOf('be18') + 1);
    expect(found?.conv.hex).toBe('#BE185D');
    expect(colorAtOffset(text, 0)).toBeNull();
  });
});
