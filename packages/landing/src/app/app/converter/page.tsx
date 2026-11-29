import type { Metadata } from 'next';
import type { FC } from 'react';
import Converter from './converter';

export const metadata: Metadata = {
  title: 'Color tools',
  description:
    'Convert colours, generate palettes and browse Figma palettes — the colors-core Rust engine compiled to WebAssembly.',
  alternates: { canonical: '/app/converter/' },
};

const ConverterPage: FC = () => <Converter />;

export default ConverterPage;
