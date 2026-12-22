import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { COLOR_TOOLS } from '@/components/color-tools';
import AppsHub from '../page';

describe('Apps hub', () => {
  it('renders a card for every colour tool', () => {
    render(<AppsHub />);
    expect(
      screen.getByRole('heading', { name: /colour tools in the browser/i })
    ).toBeInTheDocument();
    for (const tool of COLOR_TOOLS) {
      const link = screen.getByRole('link', { name: new RegExp(tool.title) });
      expect(link).toHaveAttribute('href', `/app/${tool.slug}`);
    }
  });

  it('links to the open-colors CLI on GitHub', () => {
    render(<AppsHub />);
    expect(screen.getByRole('link', { name: /colors cli/i })).toHaveAttribute(
      'href',
      'https://github.com/hieudoanm/open.colors'
    );
  });
});
