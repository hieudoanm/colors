import type { Metadata } from 'next';
import { Inter } from 'next/font/google';
import type { FC, ReactNode } from 'react';
import Footer from '@/components/molecules/Footer';
import Navbar from '@/components/molecules/Navbar';
import './globals.css';

const THEME_INIT_SCRIPT = `(function(){try{var t=localStorage.getItem('colors-theme');if(!t){t=window.matchMedia('(prefers-color-scheme: dark)').matches?'colors-dark':'colors';}document.documentElement.setAttribute('data-theme',t);}catch(e){}})();`;

const inter = Inter({ subsets: ['latin'] });

const GITHUB = 'https://github.com/hieudoanm/colors';
const BASE = process.env.NODE_ENV === 'production' ? '/colors' : '';
const LOGO =
  process.env.NODE_ENV === 'production'
    ? '/colors/favicon.svg'
    : '/favicon.svg';

const NAV_LINKS = [
  { label: 'Features', href: '#features' },
  { label: 'Demo', href: '#demo' },
  { label: 'App', href: '/app/' },
  { label: 'Install', href: '#install' },
];

const DESCRIPTION =
  'Convert colours between HEX, RGB, HSL, HCL, OKLCH and CMYK, generate tonal palettes, and browse Figma palettes — one small Rust binary.';

export const metadata: Metadata = {
  metadataBase: new URL('https://hieudoanm.github.io/colors/'),
  title: {
    default: 'colors — every colour space, one binary',
    template: '%s — colors',
  },
  description: DESCRIPTION,
  keywords: [
    'colour conversion',
    'color converter',
    'HEX RGB HSL',
    'OKLCH',
    'HCL',
    'CMYK',
    'color palette generator',
    'Figma palette',
    'Rust',
    'CLI',
  ],
  authors: [{ name: 'hieudoan', url: 'https://github.com/hieudoanm/colors' }],
  category: 'software',
  openGraph: {
    siteName: 'colors',
    type: 'website',
    title: 'colors — every colour space, one binary',
    description: DESCRIPTION,
    url: 'https://hieudoanm.github.io/colors/',
    images: ['/og.png'],
  },
  twitter: { card: 'summary_large_image', images: ['/og.png'] },
  icons: {
    icon: [
      { url: `${BASE}/favicon.ico`, sizes: 'any' },
      { url: `${BASE}/favicon.svg`, type: 'image/svg+xml' },
    ],
  },
};

const JSON_LD = {
  '@context': 'https://schema.org',
  '@graph': [
    {
      '@type': 'WebSite',
      name: 'colors',
      url: 'https://hieudoanm.github.io/colors/',
      description: DESCRIPTION,
    },
    {
      '@type': 'SoftwareApplication',
      name: 'colors',
      applicationCategory: 'DeveloperApplication',
      description: DESCRIPTION,
      url: 'https://hieudoanm.github.io/colors/',
      codeRepository: 'https://github.com/hieudoanm/colors',
      offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
    },
  ],
};

interface RootLayoutProps {
  children: ReactNode;
}

const RootLayout: FC<RootLayoutProps> = ({ children }) => (
  <html
    lang="en"
    data-theme="colors"
    suppressHydrationWarning
    className={`scroll-smooth antialiased motion-reduce:scroll-auto ${inter.className}`}>
    <body className="bg-base-100 text-base-content m-0 leading-relaxed">
      <script dangerouslySetInnerHTML={{ __html: THEME_INIT_SCRIPT }} />
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(JSON_LD) }}
      />
      <Navbar
        name="colors"
        logoSrc={LOGO}
        links={NAV_LINKS}
        githubUrl={GITHUB}
      />
      {children}
      <Footer
        name="colors"
        tagline="every colour space, one binary"
        githubUrl={GITHUB}
      />
    </body>
  </html>
);

export default RootLayout;
