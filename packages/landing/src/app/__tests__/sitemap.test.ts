import type { MetadataRoute } from 'next';
import { describe, expect, it } from 'vitest';
import { COLOR_TOOLS } from '@/components/color-tools';
import sitemap from '../sitemap';

describe('sitemap', () => {
  it('returns the site root and every page', () => {
    const entries: MetadataRoute.Sitemap = sitemap();
    const urls = entries.map((e) => e.url);
    expect(urls[0]).toBe('https://hieudoanm.github.io/open.colors/');
    expect(urls).toContain('https://hieudoanm.github.io/open.colors/app/');
    for (const tool of COLOR_TOOLS) {
      expect(urls).toContain(
        `https://hieudoanm.github.io/open.colors/app/${tool.slug}/`
      );
    }
    expect(urls).toContain(
      'https://hieudoanm.github.io/open.colors/downloads/'
    );
    expect(new Set(urls).size).toBe(urls.length);
  });
});
