import type { FC } from 'react';
import {
  PiArrowsLeftRight,
  PiArrowsMerge,
  PiCircleHalf,
  PiCompassRose,
  PiDrop,
  PiEye,
  PiEyeSlash,
  PiEyedropper,
  PiFigmaLogo,
  PiGradient,
  PiPaintBrush,
  PiPalette,
  PiRuler,
  PiShuffle,
  PiSlidersHorizontal,
  PiSwatches,
  PiThermometer,
} from 'react-icons/pi';

import { ColorAdjusterTool } from './adjuster';
import { ColorBlindnessTool } from './color-blindness';
import { ColorConverterTool } from './converter';
import { ContrastTool } from './contrast';
import { CssScaleTool } from './css-scale';
import { FigmaTool } from './figma';
import { GradientTool } from './gradient';
import { ColorMixerTool } from './mixer';
import { OpacityTool } from './opacity';
import { PaletteTool } from './palette';
import { RandomTool } from './random';
import { ColorSchemesTool } from './schemes';
import { ShadesTintsTool } from './shades-tints';
import { TemperatureTool } from './temperature';
import { ThemeTool } from './theme';
import { TintShadeToneTool } from './tint-shade-tone';
import { ColorWheelTool } from './wheel';

export interface ColorTool {
  slug: string;
  title: string;
  description: string;
  icon: typeof PiPalette;
  /** Whether the tool needs the WebAssembly engine loaded first. */
  wasm: boolean;
  Component: FC;
}

export const COLOR_TOOLS: ColorTool[] = [
  {
    slug: 'converter',
    title: 'Converter',
    description:
      'Parse any colour notation and convert it to HEX, RGB, HSL, HSV, HCL, OKLCH, CMYK and luminance.',
    icon: PiArrowsLeftRight,
    wasm: true,
    Component: ColorConverterTool,
  },
  {
    slug: 'adjuster',
    title: 'Adjuster',
    description:
      'Fine-tune a colour with HSL sliders while preserving its family.',
    icon: PiSlidersHorizontal,
    wasm: true,
    Component: ColorAdjusterTool,
  },
  {
    slug: 'random',
    title: 'Random',
    description:
      'Roll a random colour, a harmonious palette or a seeded set of swatches.',
    icon: PiShuffle,
    wasm: true,
    Component: RandomTool,
  },
  {
    slug: 'wheel',
    title: 'Colour wheel',
    description:
      'Pick a hue on the wheel and see complementary, split, analogous and triadic harmonies.',
    icon: PiCompassRose,
    wasm: true,
    Component: ColorWheelTool,
  },
  {
    slug: 'schemes',
    title: 'Schemes',
    description:
      'Complementary, analogous, triadic and monochromatic schemes from one base colour.',
    icon: PiSwatches,
    wasm: true,
    Component: ColorSchemesTool,
  },
  {
    slug: 'mixer',
    title: 'Mixer',
    description: 'Blend two colours with a weighted RGB average.',
    icon: PiArrowsMerge,
    wasm: true,
    Component: ColorMixerTool,
  },
  {
    slug: 'contrast',
    title: 'Contrast',
    description:
      'WCAG contrast ratio between foreground and background with AA/AAA pass badges.',
    icon: PiRuler,
    wasm: true,
    Component: ContrastTool,
  },
  {
    slug: 'color-blindness',
    title: 'Colour blindness',
    description:
      'Simulate protanopia, deuteranopia and tritanopia views of any colour.',
    icon: PiEyeSlash,
    wasm: true,
    Component: ColorBlindnessTool,
  },
  {
    slug: 'temperature',
    title: 'Temperature',
    description:
      'Classify warm/cool/neutral hues and convert Kelvin values to RGB.',
    icon: PiThermometer,
    wasm: true,
    Component: TemperatureTool,
  },
  {
    slug: 'shades-tints',
    title: 'Shades & tints',
    description:
      'An evenly spaced scale from black through the base colour to white.',
    icon: PiGradient,
    wasm: true,
    Component: ShadesTintsTool,
  },
  {
    slug: 'tint-shade-tone',
    title: 'Tint / shade / tone',
    description: 'Mix a colour toward white, black or gray across six weights.',
    icon: PiPaintBrush,
    wasm: true,
    Component: TintShadeToneTool,
  },
  {
    slug: 'opacity',
    title: 'Opacity',
    description:
      'Composite a translucent colour over white and black backgrounds.',
    icon: PiDrop,
    wasm: true,
    Component: OpacityTool,
  },
  {
    slug: 'css-scale',
    title: 'CSS scale',
    description:
      'Export a shades-and-tints scale as copy-paste CSS custom properties.',
    icon: PiEyedropper,
    wasm: true,
    Component: CssScaleTool,
  },
  {
    slug: 'gradient',
    title: 'Gradient',
    description: 'Build a two- or three-stop linear or radial CSS gradient.',
    icon: PiEye,
    wasm: true,
    Component: GradientTool,
  },
  {
    slug: 'palette',
    title: 'Palette',
    description:
      'Generate a tonal palette — mono, analogous, triadic or complementary — with a chosen number of steps.',
    icon: PiPalette,
    wasm: true,
    Component: PaletteTool,
  },
  {
    slug: 'figma',
    title: 'Figma',
    description:
      'Browse the 144-palette Figma directory and find the closest named colour to any hex.',
    icon: PiFigmaLogo,
    wasm: true,
    Component: FigmaTool,
  },
  {
    slug: 'theme',
    title: 'Theme colours',
    description:
      'The active DaisyUI theme roles as CSS variables, click to copy.',
    icon: PiCircleHalf,
    wasm: false,
    Component: ThemeTool,
  },
];

export const toolBySlug = (slug: string): ColorTool | undefined =>
  COLOR_TOOLS.find((t) => t.slug === slug);
