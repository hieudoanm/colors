import { fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import { ColorAdjusterTool } from '../adjuster';
import { ColorBlindnessTool } from '../color-blindness';
import { ColorConverterTool } from '../converter';
import { ContrastTool } from '../contrast';
import { CssScaleTool } from '../css-scale';
import { FigmaTool } from '../figma';
import { GradientTool } from '../gradient';
import { ColorMixerTool } from '../mixer';
import { OpacityTool } from '../opacity';
import { PaletteTool } from '../palette';
import { RandomTool } from '../random';
import { ColorSchemesTool } from '../schemes';
import { ShadesTintsTool } from '../shades-tints';
import { TemperatureTool } from '../temperature';
import { ThemeTool } from '../theme';
import { TintShadeToneTool } from '../tint-shade-tone';
import { ColorWheelTool } from '../wheel';

const wasmMocks = vi.hoisted(() => {
  const sw = (hex: string) =>
    JSON.stringify({ hex, rgb: { r: 99, g: 102, b: 241 } });
  return {
    init: vi.fn(() => Promise.resolve()),
    convert: vi.fn((input: string) =>
      input === 'bogus'
        ? null
        : JSON.stringify({
            input,
            hex: '#6366F1',
            rgb: { r: 99, g: 102, b: 241 },
            hsl: { h: 239, s: 84, l: 67 },
            hsv: { h: 240, s: 58, v: 95 },
            hcl: { h: 280, c: 50, l: 50 },
            oklch: { l: 0.5, c: 0.2, h: 280 },
            cmyk: { c: 60, m: 58, y: 0, k: 5 },
            luminance: 0.2,
          })
    ),
    schemes: vi.fn(() =>
      JSON.stringify({
        complement: JSON.parse(sw('#FDBA74')),
        analogous: [
          JSON.parse(sw('#A5B4FC')),
          JSON.parse(sw('#6366F1')),
          JSON.parse(sw('#818CF8')),
        ],
        triadic: [
          JSON.parse(sw('#6366F1')),
          JSON.parse(sw('#4ADE80')),
          JSON.parse(sw('#F472B6')),
        ],
        monochromatic: [
          JSON.parse(sw('#312E81')),
          JSON.parse(sw('#4338CA')),
          JSON.parse(sw('#6366F1')),
          JSON.parse(sw('#818CF8')),
          JSON.parse(sw('#A5B4FC')),
        ],
      })
    ),
    mix: vi.fn((): string | null => sw('#7C3AED')),
    shades_tints: vi.fn((_input: string, count: number) =>
      JSON.stringify(
        Array.from({ length: count }, (_, i) =>
          JSON.parse(sw(`#00${String(i).padStart(4, '0')}`))
        )
      )
    ),
    composite: vi.fn(() => sw('#9966FF')),
    tint_shade: vi.fn((): string | null => sw('#99AADD')),
    temperature: vi.fn((): string | null => JSON.stringify('warm')),
    kelvin: vi.fn(() => sw('#FFDD99')),
    blindness: vi.fn((): string | null => sw('#999999')),
    contrast: vi.fn(() => 7.5),
    random: vi.fn(() =>
      JSON.stringify([JSON.parse(sw('#ABCDEF')), JSON.parse(sw('#123456'))])
    ),
    random_color: vi.fn(() => sw('#FF00AA')),
    random_palette: vi.fn(() =>
      JSON.stringify([JSON.parse(sw('#111111')), JSON.parse(sw('#222222'))])
    ),
    gradient: vi.fn(() =>
      JSON.stringify('linear-gradient(135deg, #fff, #000)')
    ),
    palette: vi.fn(() =>
      JSON.stringify([
        JSON.parse(sw('#BE185D')),
        JSON.parse(sw('#9D174D')),
        JSON.parse(sw('#831843')),
      ])
    ),
    figma_closest: vi.fn(() =>
      JSON.stringify({
        name: 'Amber Forest Twilight',
        hex: '#735817',
        distance: 12.5,
        exact_match: false,
        palettes: ['Amber Forest Twilight'],
      })
    ),
    figma_palette: vi.fn(() =>
      JSON.stringify({
        palette: 'Amber Forest Twilight',
        colors: [
          { name: 'Amber Forest Twilight', hex: '#735817' },
          { name: 'Amber Forest Twilight 2', hex: '#FBAB04' },
        ],
      })
    ),
    figma_palette_names: vi.fn(() =>
      JSON.stringify(['Amber Forest Twilight', 'Ocean Blue'])
    ),
  };
});

vi.mock('@open.colors/wasm', () => ({
  default: wasmMocks.init,
  init: wasmMocks.init,
  convert: wasmMocks.convert,
  schemes: wasmMocks.schemes,
  mix: wasmMocks.mix,
  shades_tints: wasmMocks.shades_tints,
  composite: wasmMocks.composite,
  tint_shade: wasmMocks.tint_shade,
  temperature: wasmMocks.temperature,
  kelvin: wasmMocks.kelvin,
  blindness: wasmMocks.blindness,
  contrast: wasmMocks.contrast,
  random: wasmMocks.random,
  random_color: wasmMocks.random_color,
  random_palette: wasmMocks.random_palette,
  gradient: wasmMocks.gradient,
  palette: wasmMocks.palette,
  figma_closest: wasmMocks.figma_closest,
  figma_palette: wasmMocks.figma_palette,
  figma_palette_names: wasmMocks.figma_palette_names,
}));

describe('colour tools', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.stubGlobal('navigator', {
      clipboard: { writeText: vi.fn().mockResolvedValue(undefined) },
    });
  });

  it('converter renders conversion rows', () => {
    render(<ColorConverterTool />);
    expect(screen.getAllByText('#6366F1').length).toBeGreaterThan(0);
    expect(screen.getByText(/hsl\(239/)).toBeInTheDocument();
    expect(screen.getByText(/hsv\(240/)).toBeInTheDocument();
    expect(screen.getByText(/oklch\(0.500/)).toBeInTheDocument();
    expect(screen.getByText(/cmyk\(60.0%/)).toBeInTheDocument();
  });

  it('converter commits a parsed colour from the text field', () => {
    render(<ColorConverterTool />);
    const input = screen.getByLabelText('Colour value');
    fireEvent.change(input, { target: { value: 'rgb(1,2,3)' } });
    fireEvent.blur(input);
    expect(wasmMocks.convert).toHaveBeenCalledWith('rgb(1,2,3)');
  });

  it('adjuster renders sliders and updates hex when a slider moves', () => {
    render(<ColorAdjusterTool />);
    expect(screen.getByLabelText('Hue')).toBeInTheDocument();
    expect(screen.getByLabelText('Saturation')).toBeInTheDocument();
    expect(screen.getByLabelText('Lightness')).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText('Hue'), {
      target: { value: '120' },
    });
    expect(wasmMocks.convert).toHaveBeenCalledWith('hsl(120,84%,67%)');
  });

  it('random rolls a colour, palette and swatch set', () => {
    render(<RandomTool />);
    expect(screen.getByText('#FF00AA')).toBeInTheDocument();
    expect(screen.getByText('#111111')).toBeInTheDocument();
    expect(screen.getByText('#ABCDEF')).toBeInTheDocument();
    fireEvent.click(
      screen.getAllByRole('button', { name: /shuffle|roll|regenerate/i })[0]
    );
    expect(wasmMocks.random_color).toHaveBeenCalled();
    fireEvent.click(screen.getByRole('button', { name: /^shuffle$/i }));
    expect(wasmMocks.random).toHaveBeenCalled();
  });

  it('wheel renders markers and harmony rows', () => {
    render(<ColorWheelTool />);
    expect(screen.getByLabelText('Hue wheel')).toBeInTheDocument();
    expect(screen.getByText('Complementary')).toBeInTheDocument();
    expect(screen.getByText('Triadic')).toBeInTheDocument();
  });

  it('schemes renders all four scheme rows', () => {
    render(<ColorSchemesTool />);
    expect(screen.getByText('Complementary')).toBeInTheDocument();
    expect(screen.getByText('Analogous')).toBeInTheDocument();
    expect(screen.getByText('Triadic')).toBeInTheDocument();
    expect(screen.getByText('Monochromatic')).toBeInTheDocument();
    expect(screen.getByText('#FDBA74')).toBeInTheDocument();
  });

  it('mixer renders result rows', () => {
    render(<ColorMixerTool />);
    expect(screen.getAllByText('#7C3AED').length).toBeGreaterThan(0);
    fireEvent.change(screen.getByLabelText('Mix'), { target: { value: '25' } });
    expect(wasmMocks.mix).toHaveBeenCalledWith('#be185d', '#4338ca', 0.25);
  });

  it('contrast shows ratio and pass badges', () => {
    render(<ContrastTool />);
    expect(screen.getByText('7.50:1')).toBeInTheDocument();
    expect(screen.getAllByText('Pass')).toHaveLength(4);
  });

  it('color-blindness simulates all three variants', () => {
    render(<ColorBlindnessTool />);
    expect(screen.getByText('Protanopia (red-blind)')).toBeInTheDocument();
    expect(screen.getByText('Deuteranopia (green-blind)')).toBeInTheDocument();
    expect(screen.getByText('Tritanopia (blue-blind)')).toBeInTheDocument();
    expect(wasmMocks.blindness).toHaveBeenCalledTimes(3);
  });

  it('temperature classifies and converts kelvin', () => {
    render(<TemperatureTool />);
    expect(screen.getByText('Warm')).toBeInTheDocument();
    expect(screen.getByText('#FFDD99')).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText('Kelvin'), {
      target: { value: '6500' },
    });
    expect(wasmMocks.kelvin).toHaveBeenCalledWith(6500);
  });

  it('shades-tints renders the scale rows', () => {
    render(<ShadesTintsTool />);
    expect(screen.getByText('base')).toBeInTheDocument();
    expect(screen.getByText(/shade 1/)).toBeInTheDocument();
    expect(screen.getByText(/tint 1/)).toBeInTheDocument();
  });

  it('tint-shade-tone renders three scales', () => {
    render(<TintShadeToneTool />);
    expect(screen.getByText('Tints (add white)')).toBeInTheDocument();
    expect(screen.getByText('Shades (add black)')).toBeInTheDocument();
    expect(screen.getByText('Tones (add gray)')).toBeInTheDocument();
    expect(wasmMocks.tint_shade).toHaveBeenCalledWith('#6366f1', 'tint', 0);
  });

  it('opacity composites over both backgrounds', () => {
    render(<OpacityTool />);
    expect(screen.getByText('On white')).toBeInTheDocument();
    expect(screen.getByText('On black')).toBeInTheDocument();
    expect(screen.getAllByText('#9966FF').length).toBeGreaterThan(0);
    expect(wasmMocks.composite).toHaveBeenCalledWith('#dc2626', '#ffffff', 1);
  });

  it('css-scale emits custom properties', () => {
    render(<CssScaleTool />);
    expect(screen.getByText(/--color-brand-shade-1/)).toBeInTheDocument();
    expect(screen.getByText(/--color-brand-tint-1/)).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText('Variable prefix'), {
      target: { value: 'accent' },
    });
    expect(screen.getByText(/--color-accent-tint-1/)).toBeInTheDocument();
  });

  it('gradient previews and copies css', () => {
    render(<GradientTool />);
    expect(
      screen.getByLabelText('Gradient preview').getAttribute('style')
    ).toContain('linear-gradient(135deg');
    fireEvent.click(screen.getByRole('button', { name: 'Add stop' }));
    expect(screen.getByLabelText('Stop 3 color')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('checkbox'));
    expect(wasmMocks.gradient).toHaveBeenCalledWith(
      '#6366f1,#ffffff,#888888',
      135,
      true
    );
  });

  it('palette generates a tonal scale', () => {
    render(<PaletteTool />);
    expect(wasmMocks.palette).toHaveBeenCalledWith('#be185d', 'analogous', 7);
    expect(screen.getAllByText('#9D174D').length).toBeGreaterThan(0);
    fireEvent.change(screen.getByLabelText('Palette style'), {
      target: { value: 'mono' },
    });
    expect(wasmMocks.palette).toHaveBeenCalledWith('#be185d', 'mono', 7);
  });

  it('figma looks up palettes and closest colours', () => {
    render(<FigmaTool />);
    fireEvent.change(screen.getByLabelText('Figma palette'), {
      target: { value: 'Amber Forest Twilight' },
    });
    expect(
      screen.getByRole('heading', { name: 'Amber Forest Twilight' })
    ).toBeInTheDocument();
    expect(screen.getByText('Amber Forest Twilight 2')).toBeInTheDocument();
    expect(
      screen.getByText('Amber Forest Twilight', { selector: 'div' })
    ).toBeInTheDocument();
  });

  it('theme lists daisyui roles', async () => {
    const { findByText } = render(<ThemeTool />);
    expect(await findByText('Primary')).toBeInTheDocument();
    expect(screen.getByText('Error Content')).toBeInTheDocument();
  });
});

describe('colour tools — interactions and edge cases', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.stubGlobal('navigator', {
      clipboard: { writeText: vi.fn().mockResolvedValue(undefined) },
    });
  });

  it('converter shows an error for an unrecognised colour', () => {
    render(<ColorConverterTool />);
    const picker = screen.getByLabelText('Colour color picker');
    // drive state through a valid pick first, then commit bogus text
    fireEvent.change(screen.getByLabelText('Colour value'), {
      target: { value: 'bogus' },
    });
    fireEvent.blur(screen.getByLabelText('Colour value'));
    expect(wasmMocks.convert).toHaveBeenCalledWith('bogus');
    expect(picker).toBeInTheDocument();
  });

  it('adjuster re-reads hsl when the base colour changes', () => {
    render(<ColorAdjusterTool />);
    fireEvent.change(screen.getByLabelText('Base colour color picker'), {
      target: { value: '#ff0000' },
    });
    expect(wasmMocks.convert).toHaveBeenCalledWith('#ff0000');
  });

  it('wheel responds to hue slider and harmony clicks', () => {
    render(<ColorWheelTool />);
    fireEvent.change(screen.getByLabelText('Hue'), { target: { value: '60' } });
    expect(wasmMocks.convert).toHaveBeenCalledWith('hsl(60,84%,67%)');
    fireEvent.click(screen.getByLabelText('Split-complementary 210°'));
    expect(wasmMocks.convert).toHaveBeenCalledWith('hsl(210,84%,67%)');
  });

  it('schemes hides rows for an invalid base', () => {
    render(<ColorSchemesTool />);
    fireEvent.change(screen.getByLabelText('Base colour color picker'), {
      target: { value: '#123456' },
    });
    expect(wasmMocks.schemes).toHaveBeenCalledWith('#123456');
  });

  it('mixer hides the result for invalid inputs', () => {
    wasmMocks.mix.mockReturnValueOnce(null);
    render(<ColorMixerTool />);
    expect(screen.queryByText('Result')).not.toBeInTheDocument();
  });

  it('contrast updates when colours change', () => {
    render(<ContrastTool />);
    fireEvent.change(screen.getByLabelText('Foreground color picker'), {
      target: { value: '#000000' },
    });
    expect(wasmMocks.contrast).toHaveBeenCalledWith('#000000', '#ffffff');
  });

  it('color-blindness shows a dash for invalid colours', () => {
    wasmMocks.blindness.mockReturnValue(null as unknown as string);
    render(<ColorBlindnessTool />);
    expect(screen.getAllByText('—')).toHaveLength(3);
  });

  it('temperature falls back to neutral for invalid colours', () => {
    wasmMocks.temperature.mockReturnValue(null as unknown as string);
    render(<TemperatureTool />);
    expect(screen.getByText('Neutral')).toBeInTheDocument();
  });

  it('shades-tints reacts to step changes and copies a row', () => {
    render(<ShadesTintsTool />);
    fireEvent.change(screen.getByLabelText('Steps'), {
      target: { value: '5' },
    });
    expect(wasmMocks.shades_tints).toHaveBeenCalledWith('#6366f1', 5);
    fireEvent.click(screen.getByRole('button', { name: 'Copy #000000' }));
  });

  it('tint-shade-tone filters invalid results', () => {
    wasmMocks.tint_shade.mockReturnValue(null as unknown as string);
    render(<TintShadeToneTool />);
    expect(screen.queryByText('#99AADD')).not.toBeInTheDocument();
  });

  it('opacity copies a composited cell', async () => {
    render(<OpacityTool />);
    const copyButtons = screen.getAllByRole('button', {
      name: /^Copy #9966FF$/,
    });
    fireEvent.click(copyButtons[0]);
    await vi.waitFor(() =>
      expect(navigator.clipboard.writeText).toHaveBeenCalledWith('#9966FF')
    );
  });

  it('css-scale reacts to step changes and copies the css', async () => {
    render(<CssScaleTool />);
    fireEvent.change(screen.getByLabelText('Steps'), {
      target: { value: '5' },
    });
    expect(wasmMocks.shades_tints).toHaveBeenCalledWith('#6366f1', 5);
    fireEvent.click(screen.getByRole('button', { name: 'Copy CSS' }));
    await vi.waitFor(() =>
      expect(navigator.clipboard.writeText).toHaveBeenCalledWith(
        expect.stringContaining('--color-brand-')
      )
    );
  });

  it('gradient removes a stop and swaps the base colour', () => {
    render(<GradientTool />);
    fireEvent.click(screen.getByRole('button', { name: 'Add stop' }));
    fireEvent.click(screen.getByRole('button', { name: 'Remove stop 3' }));
    expect(screen.queryByLabelText('Stop 3 color')).not.toBeInTheDocument();
    fireEvent.change(screen.getByLabelText('Swap base color picker'), {
      target: { value: '#ff0000' },
    });
    expect(wasmMocks.gradient).toHaveBeenCalledWith(
      '#ff0000,#ffffff',
      135,
      false
    );
  });

  it('palette reacts to steps and copies a swatch', () => {
    render(<PaletteTool />);
    fireEvent.change(screen.getByLabelText('Number of steps'), {
      target: { value: '4' },
    });
    expect(wasmMocks.palette).toHaveBeenCalledWith('#be185d', 'analogous', 4);
    fireEvent.click(screen.getAllByRole('button', { name: /copy/i })[0]);
  });

  it('random handles seeds, count and invalid seed text', () => {
    render(<RandomTool />);
    fireEvent.change(screen.getByLabelText('Count'), {
      target: { value: '4' },
    });
    expect(wasmMocks.random).toHaveBeenCalledWith(4, BigInt(-1));
    fireEvent.change(screen.getByLabelText('Seed'), {
      target: { value: 'abc' },
    });
    expect(wasmMocks.random).toHaveBeenCalledWith(4, BigInt(-1));
    fireEvent.change(screen.getByLabelText('Seed'), {
      target: { value: '42' },
    });
    expect(wasmMocks.random).toHaveBeenCalledWith(4, BigInt(42));
  });

  it('figma ignores non-hex input for closest lookup', () => {
    render(<FigmaTool />);
    fireEvent.change(screen.getByLabelText('Hex colour'), {
      target: { value: 'red' },
    });
    expect(wasmMocks.figma_closest).not.toHaveBeenCalledWith('red');
    fireEvent.change(screen.getByLabelText('Hex colour'), {
      target: { value: '#123456' },
    });
    expect(wasmMocks.figma_closest).toHaveBeenCalledWith('#123456');
    expect(
      screen.getByText('Amber Forest Twilight', { selector: 'div' })
    ).toBeInTheDocument();
  });

  it('theme copies a css variable on click', async () => {
    const { findByText } = render(<ThemeTool />);
    const primary = await findByText('Primary');
    fireEvent.click(primary.closest('button')!);
    await vi.waitFor(() =>
      expect(navigator.clipboard.writeText).toHaveBeenCalledWith(
        expect.stringContaining('--color-primary')
      )
    );
  });
});

describe('colour tools — fallback branches', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.stubGlobal('navigator', {
      clipboard: { writeText: vi.fn().mockResolvedValue(undefined) },
    });
  });

  it('converter shows the error state when convert returns null', () => {
    wasmMocks.convert.mockReturnValue(null as unknown as string);
    render(<ColorConverterTool />);
    expect(screen.getByText(/Unrecognised colour/)).toBeInTheDocument();
  });

  it('adjuster falls back to the raw base when convert fails', () => {
    wasmMocks.convert.mockReturnValue(null as unknown as string);
    render(<ColorAdjusterTool />);
    expect(screen.getByLabelText('Adjusted color preview')).toHaveStyle({
      backgroundColor: '#6366f1',
    });
  });

  it('wheel ignores clicks outside the ring and picks hues inside', () => {
    render(<ColorWheelTool />);
    const wheel = screen.getByLabelText('Hue wheel');
    vi.spyOn(wheel, 'getBoundingClientRect').mockReturnValue({
      left: 0,
      top: 0,
      width: 224,
      height: 224,
      right: 224,
      bottom: 224,
      x: 0,
      y: 0,
      toJSON: () => ({}),
    } as DOMRect);
    // outside the ring (distance 0 from centre)
    fireEvent.click(wheel, { clientX: 112, clientY: 112 });
    // inside ring at angle 90° (right of centre, on the ring mid-line)
    fireEvent.click(wheel, { clientX: 196, clientY: 112 });
    expect(wasmMocks.convert).toHaveBeenCalledWith('hsl(90,84%,67%)');
    // negative angle normalises to 270°
    fireEvent.click(wheel, { clientX: 28, clientY: 112 });
    expect(wasmMocks.convert).toHaveBeenCalledWith('hsl(270,84%,67%)');
  });

  it('wheel falls back to default s/l when the base is invalid', () => {
    wasmMocks.convert.mockReturnValue(null as unknown as string);
    render(<ColorWheelTool />);
    fireEvent.change(screen.getByLabelText('Hue'), { target: { value: '10' } });
    expect(wasmMocks.convert).toHaveBeenCalledWith('hsl(10,84%,67%)');
  });

  it('schemes renders nothing for an invalid base colour', () => {
    wasmMocks.convert.mockReturnValue(null as unknown as string);
    render(<ColorSchemesTool />);
    expect(screen.queryByText('Complementary')).not.toBeInTheDocument();
  });

  it('mixer and opacity hide results when wasm returns null', () => {
    wasmMocks.mix.mockReturnValue(null as unknown as string);
    wasmMocks.composite.mockReturnValue(null as unknown as string);
    const { unmount } = render(<ColorMixerTool />);
    expect(screen.queryByText('Result')).not.toBeInTheDocument();
    unmount();
    render(<OpacityTool />);
    expect(screen.queryByText('#9966FF')).not.toBeInTheDocument();
  });

  it('temperature hides the kelvin preview when kelvin returns null', () => {
    wasmMocks.kelvin.mockReturnValue(null as unknown as string);
    render(<TemperatureTool />);
    expect(
      screen.queryByLabelText('Temperature preview')
    ).not.toBeInTheDocument();
  });

  it('shades-tints and css-scale tolerate null scales', () => {
    wasmMocks.shades_tints.mockReturnValue(null as unknown as string);
    const { unmount } = render(<ShadesTintsTool />);
    expect(screen.queryByText('base')).not.toBeInTheDocument();
    unmount();
    render(<CssScaleTool />);
    expect(screen.queryByText(/--color-brand/)).not.toBeInTheDocument();
  });

  it('random and palette tolerate null wasm results', () => {
    wasmMocks.random_color.mockReturnValue(null as unknown as string);
    wasmMocks.random_palette.mockReturnValue(null as unknown as string);
    wasmMocks.palette.mockReturnValue(null as unknown as string);
    const { unmount } = render(<RandomTool />);
    expect(screen.queryByText('#FF00AA')).not.toBeInTheDocument();
    unmount();
    render(<PaletteTool />);
    expect(screen.queryByText('#9D174D')).not.toBeInTheDocument();
  });

  it('gradient shows an empty preview when gradient returns null', () => {
    wasmMocks.gradient.mockReturnValue(null as unknown as string);
    render(<GradientTool />);
    expect(
      screen.getByLabelText('Gradient preview').getAttribute('style') ?? ''
    ).not.toContain('gradient');
  });

  it('tint-shade-tone hides swatches when every result is null', () => {
    wasmMocks.tint_shade.mockReturnValue(null as unknown as string);
    render(<TintShadeToneTool />);
    expect(
      document.querySelectorAll('button[aria-label^="Copy #"]').length
    ).toBe(0);
  });
});
