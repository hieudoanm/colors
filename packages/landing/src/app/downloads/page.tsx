import type { Metadata } from 'next';
import type { FC } from 'react';

import {
  PiAppleLogo,
  PiCode,
  PiCommand,
  PiLinuxLogo,
  PiPuzzlePiece,
  PiTerminal,
  PiWindowsLogo,
} from 'react-icons/pi';
import DownloadsTemplate from '@/components/templates/DownloadsTemplate';
import type { DownloadCell } from '@/components/templates/DownloadsTemplate';

export const metadata: Metadata = {
  title: 'Downloads',
  description:
    'Download open.colors — every colour space, one binary — for macOS, Windows, and Linux.',
  alternates: { canonical: '/downloads/' },
};

const GITHUB = 'https://github.com/hieudoanm/open.colors';
const RELEASES = `${GITHUB}/releases/latest/download`;
const RELEASE_PAGE = `${GITHUB}/releases/latest`;
const INSTALL_SH = `curl -fsSL ${GITHUB}/raw/master/scripts/install.sh`;

const CLI: DownloadCell[] = [
  {
    name: 'macOS (Silicon)',
    icon: PiAppleLogo,
    desc: 'Apple Silicon Macs — M1 and later.',
    assets: [
      {
        label: 'Apple Silicon',
        href: `${RELEASES}/cli-open-colors-aarch64-apple-darwin`,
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
        href: `${RELEASES}/cli-open-colors-x86_64-apple-darwin`,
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
        href: `${RELEASES}/cli-open-colors-x86_64-unknown-linux-gnu`,
      },
      {
        label: 'ARM64',
        href: `${RELEASES}/cli-open-colors-aarch64-unknown-linux-gnu`,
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
        href: `${RELEASES}/cli-open-colors-x86_64-pc-windows-msvc.exe`,
      },
      {
        label: 'ARM64 (.exe)',
        href: `${RELEASES}/cli-open-colors-aarch64-pc-windows-msvc.exe`,
      },
    ],
  },
];

const EXTENSIONS: DownloadCell[] = [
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
    desc: '/open-colors slash command — runs the open-colors CLI for you.',
    assets: [
      {
        label: 'Install (.tar.gz)',
        href: `${RELEASES}/extension-zed-open-colors.tar.gz`,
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
        href: `${RELEASES}/extension-jetbrains-open-colors.zip`,
      },
    ],
  },
];

const Downloads: FC = () => (
  <DownloadsTemplate
    title="Download open.colors"
    tagline="Colour conversion, palettes and Figma lookups in a single static binary — fully offline."
    releaseUrl={RELEASE_PAGE}
    sections={[
      { icon: PiTerminal, title: 'CLI', cells: CLI, dropdown: true },
      {
        icon: PiPuzzlePiece,
        title: 'Editors Extensions',
        cells: EXTENSIONS,
        note: (
          <>
            <p className="text-base-content/60 mt-6 text-sm">
              VS Code: <code>code --install-extension</code> or Extensions →
              Install from VSIX. Zed: install the tarball via the extensions UI.
              JetBrains: Settings → Plugins → Install Plugin from Disk. The Zed
              and JetBrains extensions shell out to the <code>open-colors</code>{' '}
              CLI — install it first or they fetch a release binary
              automatically.
            </p>
          </>
        ),
      },
    ]}
    panels={[
      {
        icon: PiTerminal,
        title: 'Install script',
        body: (
          <>
            Picks the right binary for your platform and installs it to{' '}
            <code>~/.local/bin</code>. Falls back to building from source if no
            prebuilt binary matches.
          </>
        ),
        command: INSTALL_SH,
      },
    ]}
  />
);

export default Downloads;
