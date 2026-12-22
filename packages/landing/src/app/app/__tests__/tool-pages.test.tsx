import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import { COLOR_TOOLS } from '@/components/color-tools';
import AdjusterPage from '../adjuster/page';
import BlindnessPage from '../color-blindness/page';
import ContrastPage from '../contrast/page';
import ConverterPage from '../converter/page';
import CssScalePage from '../css-scale/page';
import FigmaPage from '../figma/page';
import GradientPage from '../gradient/page';
import MixerPage from '../mixer/page';
import OpacityPage from '../opacity/page';
import PalettePage from '../palette/page';
import RandomPage from '../random/page';
import SchemesPage from '../schemes/page';
import ShadesTintsPage from '../shades-tints/page';
import TemperaturePage from '../temperature/page';
import ThemePage from '../theme/page';
import TintShadeTonePage from '../tint-shade-tone/page';
import WheelPage from '../wheel/page';

vi.mock('@open.colors/wasm', () => ({
  default: vi.fn(() => Promise.resolve()),
  init: vi.fn(() => Promise.resolve()),
}));

const PAGES: Record<string, React.ComponentType> = {
  adjuster: AdjusterPage,
  'color-blindness': BlindnessPage,
  contrast: ContrastPage,
  converter: ConverterPage,
  'css-scale': CssScalePage,
  figma: FigmaPage,
  gradient: GradientPage,
  mixer: MixerPage,
  opacity: OpacityPage,
  palette: PalettePage,
  random: RandomPage,
  schemes: SchemesPage,
  'shades-tints': ShadesTintsPage,
  temperature: TemperaturePage,
  theme: ThemePage,
  'tint-shade-tone': TintShadeTonePage,
  wheel: WheelPage,
};

describe('tool pages', () => {
  it('has a page for every registered tool', () => {
    expect(Object.keys(PAGES).sort()).toEqual(
      COLOR_TOOLS.map((t) => t.slug).sort()
    );
  });

  for (const tool of COLOR_TOOLS) {
    it(`renders /app/${tool.slug}/ with its title and back link`, () => {
      const Page = PAGES[tool.slug];
      render(<Page />);
      expect(
        screen.getByRole('heading', { level: 1, name: tool.title })
      ).toBeInTheDocument();
      expect(screen.getByRole('link', { name: /all tools/i })).toHaveAttribute(
        'href',
        '/app'
      );
    });
  }
});
