import type { MetadataRoute } from 'next';

import { COLOR_TOOLS } from '@/components/color-tools';

export const dynamic = 'force-static';

const SITE_URL = 'https://hieudoanm.github.io/open.colors/';

const sitemap = (): MetadataRoute.Sitemap => [
  { url: `${SITE_URL}`, changeFrequency: 'weekly', priority: 1 },
  { url: `${SITE_URL}app/`, changeFrequency: 'monthly', priority: 0.8 },
  ...COLOR_TOOLS.map((tool) => ({
    url: `${SITE_URL}app/${tool.slug}/`,
    changeFrequency: 'monthly' as const,
    priority: 0.7,
  })),
  { url: `${SITE_URL}downloads/`, changeFrequency: 'weekly', priority: 0.8 },
];

export default sitemap;
