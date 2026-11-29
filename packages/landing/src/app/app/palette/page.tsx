import type { Metadata } from 'next';
import type { FC } from 'react';
import Link from 'next/link';
import { PiArrowLeft } from 'react-icons/pi';

import { COLOR_TOOLS } from '@/components/color-tools';
import { WasmGate } from '@/components/color-tools/shared';

const tool = COLOR_TOOLS.find((t) => t.slug === 'palette')!;

export const metadata: Metadata = {
  title: 'Palette',
  description:
    'Generate a tonal palette — mono, analogous, triadic or complementary — with a chosen number of steps.',
  alternates: { canonical: '/app/palette/' },
};

const { Component } = tool;

const Page: FC = () => (
  <main className="mx-auto w-full max-w-4xl px-5 py-12">
    <Link
      href="/app/"
      className="text-primary mb-6 inline-flex items-center gap-1.5 text-sm font-semibold">
      <PiArrowLeft className="h-4 w-4" />
      All tools
    </Link>
    <div className="mb-8">
      <h1 className="text-base-content m-0 text-3xl font-bold tracking-tight text-balance md:text-4xl">
        {tool.title}
      </h1>
      <p className="text-base-content/60 mt-3 max-w-2xl">{tool.description}</p>
    </div>
    <WasmGate>
      <Component />
    </WasmGate>
  </main>
);

export default Page;
