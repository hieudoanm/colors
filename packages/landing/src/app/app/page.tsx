import type { Metadata } from 'next';
import type { FC } from 'react';
import Link from 'next/link';
import type { IconType } from 'react-icons';
import { PiArrowRight, PiPalette, PiSwatches } from 'react-icons/pi';

export const metadata: Metadata = {
  title: 'Apps',
  description:
    'Convert colours, generate palettes and browse Figma palettes — the same colors-core Rust engine as the CLI, running in your browser.',
  alternates: { canonical: '/app/' },
};

interface AppCard {
  href: string;
  title: string;
  description: string;
  cta: string;
  icon: IconType;
}

const APPS: AppCard[] = [
  {
    href: '/app/converter/',
    title: 'Color tools',
    description:
      'Convert any colour notation to every colour space, generate tonal palettes, pick random colours and explore the Figma palette directory.',
    cta: 'Open color tools',
    icon: PiPalette,
  },
];

const AppPage: FC = () => (
  <main className="mx-auto w-full max-w-5xl px-5 py-16">
    <div className="mb-10 text-center">
      <p className="text-primary text-sm font-semibold tracking-wide uppercase">
        Browser apps
      </p>
      <h1 className="text-base-content m-0 mt-2 text-3xl font-bold tracking-tight text-balance md:text-4xl">
        Colour tools in the browser.
      </h1>
      <p className="text-base-content/60 mx-auto mt-3 max-w-2xl text-lg">
        The same <code>colors-core</code> Rust engine that powers the CLI runs
        here as WebAssembly. Nothing is uploaded.
      </p>
    </div>

    <div className="grid grid-cols-1 gap-6 md:grid-cols-2">
      {APPS.map((app) => {
        const Icon = app.icon;
        return (
          <Link
            key={app.href}
            href={app.href}
            className="border-base-content/10 bg-base-100 hover:border-primary/50 group rounded-2xl border p-6 transition-colors">
            <div className="bg-primary/10 text-primary mb-4 inline-flex rounded-xl p-3">
              <Icon className="h-6 w-6" />
            </div>
            <h2 className="text-base-content m-0 text-xl font-bold">
              {app.title}
            </h2>
            <p className="text-base-content/60 mt-2 text-sm">
              {app.description}
            </p>
            <span className="text-primary mt-4 inline-flex items-center gap-1 text-sm font-semibold">
              {app.cta}
              <PiArrowRight className="h-4 w-4 transition-transform group-hover:translate-x-1" />
            </span>
          </Link>
        );
      })}
    </div>

    <div className="border-base-content/10 bg-base-100 mt-10 flex items-center gap-4 rounded-2xl border p-6">
      <PiSwatches className="text-primary h-8 w-8 shrink-0" />
      <p className="text-base-content/60 text-sm">
        Prefer the terminal? The{' '}
        <a
          href="https://github.com/hieudoanm/colors"
          target="_blank"
          rel="noreferrer"
          className="text-primary font-semibold">
          colors CLI
        </a>{' '}
        ships the same conversions, palettes and Figma lookups as a single
        static binary.
      </p>
    </div>
  </main>
);

export default AppPage;
