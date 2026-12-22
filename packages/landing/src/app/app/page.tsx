import type { Metadata } from 'next';
import type { FC } from 'react';
import Link from 'next/link';
import { PiArrowRight } from 'react-icons/pi';

import { COLOR_TOOLS } from '@/components/color-tools';

export const metadata: Metadata = {
  title: 'Apps',
  description:
    'Seventeen colour tools — conversion, harmony, perception, scales, CSS export and Figma lookup — the same open-colors-core Rust engine as the CLI, running in your browser.',
  alternates: { canonical: '/app/' },
};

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
        The same <code>open-colors-core</code> Rust engine that powers the CLI
        runs here as WebAssembly. Nothing is uploaded.
      </p>
    </div>

    <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
      {COLOR_TOOLS.map((tool) => {
        const Icon = tool.icon;
        return (
          <Link
            key={tool.slug}
            href={`/app/${tool.slug}/`}
            className="border-base-content/10 bg-base-100 hover:border-primary/50 group rounded-2xl border p-5 transition-colors">
            <div className="bg-primary/10 text-primary mb-3 inline-flex rounded-xl p-2.5">
              <Icon className="h-5 w-5" />
            </div>
            <h2 className="text-base-content m-0 text-base font-bold">
              {tool.title}
            </h2>
            <p className="text-base-content/60 mt-1.5 text-sm">
              {tool.description}
            </p>
            <span className="text-primary mt-3 inline-flex items-center gap-1 text-xs font-semibold">
              Open
              <PiArrowRight className="h-3.5 w-3.5 transition-transform group-hover:translate-x-1" />
            </span>
          </Link>
        );
      })}
    </div>

    <div className="border-base-content/10 bg-base-100 mt-10 flex items-center gap-4 rounded-2xl border p-6">
      <p className="text-base-content/60 text-sm">
        Prefer the terminal? The{' '}
        <a
          href="https://github.com/hieudoanm/open.colors"
          target="_blank"
          rel="noreferrer"
          className="text-primary font-semibold">
          open-colors CLI
        </a>{' '}
        ships the same conversions, palettes and Figma lookups as a single
        static binary.
      </p>
    </div>
  </main>
);

export default AppPage;
