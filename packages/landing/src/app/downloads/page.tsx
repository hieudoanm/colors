import type { Metadata } from 'next';
import type { FC, ReactNode } from 'react';
import type { IconType } from 'react-icons';
import {
  PiAppleLogo,
  PiCode,
  PiCommand,
  PiDownloadSimple,
  PiLinuxLogo,
  PiPuzzlePiece,
  PiTerminal,
  PiWindowsLogo,
} from 'react-icons/pi';

export const metadata: Metadata = {
  title: 'Downloads',
  description:
    'Download colors — every colour space, one binary — for macOS, Windows, and Linux.',
  alternates: { canonical: '/downloads/' },
};

const GITHUB = 'https://github.com/hieudoanm/colors';
const RELEASES = `${GITHUB}/releases/latest/download`;
const RELEASE_PAGE = `${GITHUB}/releases/latest`;
const INSTALL_SH = `curl -fsSL ${GITHUB}/raw/master/scripts/install.sh`;

interface Asset {
  label: string;
  href: string;
}

interface Cell {
  name: string;
  icon: IconType;
  desc: string;
  assets: Asset[];
}

const CLI: Cell[] = [
  {
    name: 'macOS (Silicon)',
    icon: PiAppleLogo,
    desc: 'Apple Silicon Macs — M1 and later.',
    assets: [
      {
        label: 'Apple Silicon',
        href: `${RELEASES}/cli-colors-aarch64-apple-darwin`,
      },
    ],
  },
  {
    name: 'macOS (Intel)',
    icon: PiAppleLogo,
    desc: 'Intel-based Macs.',
    assets: [
      {
        label: 'Intel',
        href: `${RELEASES}/cli-colors-x86_64-apple-darwin`,
      },
    ],
  },
  {
    name: 'Linux',
    icon: PiLinuxLogo,
    desc: 'x86_64 GNU/Linux distributions.',
    assets: [
      {
        label: 'x86_64',
        href: `${RELEASES}/cli-colors-x86_64-unknown-linux-gnu`,
      },
    ],
  },
  {
    name: 'Windows',
    icon: PiWindowsLogo,
    desc: 'Windows 10/11, x86_64.',
    assets: [
      {
        label: '.exe',
        href: `${RELEASES}/cli-colors-x86_64-pc-windows-msvc.exe`,
      },
    ],
  },
];

const EXTENSIONS: Cell[] = [
  {
    name: 'VS Code',
    icon: PiCode,
    desc: 'Colour highlighting, picker, hover and convert command.',
    assets: [
      {
        label: 'Install (.vsix)',
        href: `${RELEASES}/extension-vscode-colors.vsix`,
      },
    ],
  },
  {
    name: 'Zed',
    icon: PiCommand,
    desc: '/colors slash command — runs the colors CLI for you.',
    assets: [
      {
        label: 'Install (.tar.gz)',
        href: `${RELEASES}/extension-zed-colors.tar.gz`,
      },
    ],
  },
  {
    name: 'JetBrains',
    icon: PiPuzzlePiece,
    desc: 'Convert Colour, Generate Palette and Random Colours actions.',
    assets: [
      {
        label: 'Install (.zip)',
        href: `${RELEASES}/extension-jetbrains-colors.zip`,
      },
    ],
  },
];

function Section({
  icon: Icon,
  title,
  children,
}: {
  icon: IconType;
  title: string;
  children: ReactNode;
}) {
  return (
    <div className="mb-12 last:mb-0">
      <h2 className="text-base-content mb-6 flex items-center gap-2 text-2xl leading-tight">
        <Icon className="text-primary h-6 w-6" />
        {title}
      </h2>
      {children}
    </div>
  );
}

function CardGrid({ cells, cols }: { cells: Cell[]; cols: string }) {
  const visible = cells.filter((c) => c.assets.length > 0);
  if (visible.length === 0) return null;
  return (
    <div className={`grid grid-cols-1 gap-6 sm:grid-cols-2 ${cols}`}>
      {visible.map((c) => (
        <div
          key={c.name}
          className="card border-base-300 bg-base-100 border p-6">
          <div className="bg-primary/10 text-primary mb-3.5 flex h-11 w-11 items-center justify-center rounded-lg">
            <c.icon className="h-6 w-6" />
          </div>
          <h3 className="text-base-content m-0 text-lg leading-tight">
            {c.name}
          </h3>
          <p className="text-base-content/60 mt-1 truncate text-sm">{c.desc}</p>
          <div className="mt-4 flex flex-col gap-2">
            {c.assets.map((a) => (
              <a
                key={a.href}
                href={a.href}
                className="btn btn-primary btn-sm gap-2">
                <PiDownloadSimple className="h-3.5 w-3.5" />
                {a.label}
              </a>
            ))}
          </div>
        </div>
      ))}
    </div>
  );
}

const Downloads: FC = () => (
  <main>
    <section className="py-20">
      <div className="mx-auto w-full max-w-6xl px-5">
        <div className="mx-auto mb-12 max-w-2xl text-center">
          <h1 className="m-0 text-4xl leading-tight tracking-normal text-balance">
            Download colors
          </h1>
          <p className="text-base-content/60 mt-3 text-lg">
            Colour conversion, palettes and Figma lookups in a single static
            binary — fully offline.
          </p>
          <p className="text-base-content/60 mt-3 text-lg">
            Assets are in the{' '}
            <a href={RELEASE_PAGE} className="text-primary">
              latest release
            </a>
            .
          </p>
        </div>

        <Section icon={PiTerminal} title="CLI">
          <CardGrid cells={CLI} cols="lg:grid-cols-4" />
        </Section>

        <Section icon={PiPuzzlePiece} title="Editor extensions">
          <CardGrid cells={EXTENSIONS} cols="lg:grid-cols-3" />
          <p className="text-base-content/60 mt-6 text-sm">
            VS Code: <code>code --install-extension</code> or Extensions →
            Install from VSIX. Zed: install the tarball via the extensions UI.
            JetBrains: Settings → Plugins → Install Plugin from Disk. The Zed
            and JetBrains extensions shell out to the <code>colors</code> CLI —
            install it first or they fetch a release binary automatically.
          </p>
        </Section>

        <div className="border-base-300 bg-base-200/50 rounded-2xl border p-6">
          <h2 className="text-base-content m-0 mb-2 flex items-center gap-2 text-lg leading-tight">
            <PiTerminal className="text-primary h-5 w-5" />
            Install script
          </h2>
          <p className="text-base-content/60 mb-4 text-sm">
            Picks the right binary for your platform and installs it to{' '}
            <code>~/.local/bin</code>. Falls back to building from source if no
            prebuilt binary matches.
          </p>
          <pre className="bg-base-300 overflow-x-auto rounded-lg p-4 font-mono text-sm">
            <code>{INSTALL_SH}</code>
          </pre>
        </div>
      </div>
    </section>
  </main>
);

export default Downloads;
