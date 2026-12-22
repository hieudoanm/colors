import type { Metadata, NextPage } from 'next';
import Link from 'next/link';
import CTA from '@/components/molecules/CTA';
import Features, { type Feature } from '@/components/molecules/Features';
import Hero from '@/components/molecules/Hero';
import SectionHead from '@/components/molecules/SectionHead';
import Terminal from '@/components/molecules/Terminal';
import {
  PiPalette,
  PiSwatches,
  PiShuffle,
  PiFigmaLogo,
  PiCode,
  PiTerminalWindow,
  PiCircleHalf,
  PiPaintBrush,
} from 'react-icons/pi';

export const metadata: Metadata = {
  alternates: { canonical: '/' },
};

const GITHUB = 'https://github.com/hieudoanm/open.colors';

const FEATURES: Feature[] = [
  {
    icon: PiPalette,
    title: 'Every colour space',
    body: 'Convert any notation — hex, rgb(), hsl(), hcl(), oklch(), cmyk() — to all of HEX, RGB, HSL, HCL, OKLCH and CMYK in one shot.',
  },
  {
    icon: PiPaintBrush,
    title: 'Tonal palettes',
    body: 'Generate mono, analogous, triadic or complementary ramps around any base colour, with a configurable step count.',
  },
  {
    icon: PiFigmaLogo,
    title: 'Figma palettes built in',
    body: 'Look up the closest named Figma colour for any hex, browse palette names, or dump every palette with its swatches.',
  },
  {
    icon: PiShuffle,
    title: 'Random colours',
    body: 'Pick random colours for inspiration — optionally with a seed for reproducible output.',
  },
  {
    icon: PiCircleHalf,
    title: 'Luminance & contrast',
    body: 'Every conversion reports relative luminance; --json adds WCAG contrast ratios against white and black.',
  },
  {
    icon: PiCode,
    title: 'JSON output',
    body: '--json emits machine-readable conversions and palettes for scripts, build tools and editors.',
  },
  {
    icon: PiTerminalWindow,
    title: 'ANSI swatches',
    body: '--swatch prints truecolour blocks next to every hex value — previews right in your terminal.',
  },
  {
    icon: PiSwatches,
    title: 'No dependencies',
    body: 'A single small Rust binary. Parsing, conversions and palette math are all in-process — nothing to install.',
  },
];

const HERO_LINES = [
  '$ open-colors convert "#be185d"',
  'Input    : #be185d',
  'HEX      : #BE185D',
  'RGB      : rgb(190, 24, 93)',
  'HSL      : h=335.06°, s=77.57%, l=41.96%',
  'HCL      : h=4.56°, c=64.91, l=41.84',
  'OKLCH    : L=0.525, C=0.199, H=3.96°',
  'CMYK     : C=0.0%, M=87.4%, Y=51.1%, K=25.5%',
  'Luminance: 0.124',
];

const DEMO_TERMINALS: {
  caption: string;
  lines: string[];
}[] = [
  {
    caption: 'Convert anything',
    lines: [
      '$ open-colors convert "hsl(210, 50%, 40%)"',
      'Input    : hsl(210, 50%, 40%)',
      'HEX      : #336699',
      'RGB      : rgb(51, 102, 153)',
      'HSL      : h=210.00°, s=50.00%, l=40.00%',
      'HCL      : h=269.74°, c=32.85, l=42.01',
      'OKLCH    : L=0.499, C=0.099, H=250.43°',
      'CMYK     : C=66.7%, M=33.3%, Y=0.0%, K=40.0%',
      'Luminance: 0.125',
    ],
  },
  {
    caption: 'Tonal palette',
    lines: [
      '$ open-colors palette "#be185d" -s analogous -n 5',
      'Palette (analogous) around #BE185D',
      '  #360732',
      '  #8C1263',
      '  #E21D6F',
      '  #ED7387',
      '  #F8CDC9',
    ],
  },
  {
    caption: 'Figma lookup',
    lines: [
      '$ open-colors figma hex "#be185d"',
      'Closest match: #CC2454 Rose Garnet Meadow (distance: 20.52)',
      'Palette: Rose Garnet Meadow',
    ],
  },
  {
    caption: 'JSON output',
    lines: [
      '$ open-colors convert "#be185d" --json',
      '{',
      '  "cmyk": {',
      '    "c": 0.0,',
      '    "k": 25.49019607843137,',
      '    "m": 87.36842105263159,',
      '    "y": 51.05263157894736',
      '  },',
      '  "contrast_black": 3.48,',
      '  "contrast_white": 6.04,',
      '  ...',
      '}',
    ],
  },
  {
    caption: 'Random colours',
    lines: [
      '$ open-colors random 3 --seed 7',
      '#6304E6  rgb(99, 4, 230)',
      '#95733F  rgb(149, 115, 63)',
      '#775322  rgb(119, 83, 34)',
    ],
  },
  {
    caption: 'Browse Figma palettes',
    lines: [
      '$ open-colors figma palettes',
      'Palette: Amber Forest Twilight',
      '  #735817 Amber Forest Twilight',
      '  #FBAB04 Amber Forest Twilight 2',
      '  #A96C4F Amber Forest Twilight 3',
      '  ...',
    ],
  },
];

const INSTALL_LINES = [
  '$ cargo install --git https://github.com/hieudoanm/open.colors open-colors-cli',
  '    Installed package `open-colors-cli v0.0.1`',
  '$ open-colors convert "#be185d"',
  'HEX      : #BE185D',
];

const HomePage: NextPage = () => (
  <main>
    <Hero
      title="Every colour space, one binary."
      description="Convert between HEX, RGB, HSL, HCL, OKLCH and CMYK, generate tonal palettes, and browse Figma palettes — all offline in a single Rust CLI."
      primary={{ label: 'Get started', href: '#install' }}
      secondary={{ label: 'See it in action', href: '#demo' }}
      stats={[
        { value: '6', label: 'colour spaces' },
        { value: '4', label: 'palette styles' },
        { value: '0', label: 'network calls' },
      ]}>
      <Terminal lines={HERO_LINES} />
    </Hero>

    <Features
      title="Colour math without the browser tab."
      description="Paste any colour notation and get every space at once — plus palettes and named Figma colours."
      features={FEATURES}
    />

    <section id="demo" className="bg-base-200 py-20">
      <div className="mx-auto w-full max-w-6xl px-5">
        <SectionHead
          title="See it in action"
          description="Real CLI output — conversions, palettes, Figma lookups and JSON."
        />
        <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
          {DEMO_TERMINALS.map((t) => (
            <Terminal key={t.caption} lines={t.lines} />
          ))}
        </div>
      </div>
    </section>

    <section id="install" className="py-20">
      <div className="mx-auto w-full max-w-3xl px-5">
        <SectionHead
          title="Install from source"
          description="One crate, one binary — no runtime dependencies beyond Cargo."
        />
        <Terminal lines={INSTALL_LINES} />
        <p className="text-base-content/60 mt-6 text-center text-sm">
          Prebuilt binaries for macOS, Windows and Linux are on the{' '}
          <Link href="/downloads/" className="text-primary font-semibold">
            downloads page
          </Link>
          , or install straight from the release:{' '}
          <code className="bg-base-300 rounded px-1.5 py-0.5 font-mono text-xs">
            curl -fsSL {GITHUB}/raw/master/scripts/install.sh | bash
          </code>
          . Prefer source? Clone and build:{' '}
          <code className="bg-base-300 rounded px-1.5 py-0.5 font-mono text-xs">
            git clone https://github.com/hieudoanm/open.colors && cd open.colors
            && cargo build --release
          </code>{' '}
          — the binary lands in{' '}
          <code className="bg-base-300 rounded px-1.5 py-0.5 font-mono text-xs">
            target/release/open-colors
          </code>
          . See the{' '}
          <a
            href={`${GITHUB}#readme`}
            target="_blank"
            rel="noreferrer"
            className="text-primary font-semibold">
            README
          </a>{' '}
          for details.
        </p>
      </div>
    </section>

    <CTA
      title="Ready to pick a colour?"
      description="One binary, fully offline — every colour space and palette at your fingertips."
      primary={{ label: 'View on GitHub', href: GITHUB }}
      secondary={{ label: 'Read the README', href: `${GITHUB}#readme` }}
    />
  </main>
);

export default HomePage;
