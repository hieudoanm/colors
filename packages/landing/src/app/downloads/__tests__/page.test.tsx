import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import Downloads from '../page';

const RELEASES =
  'https://github.com/hieudoanm/open.colors/releases/latest/download';

describe('Downloads', () => {
  it('exports downloads metadata', () => {
    expect(Downloads).toBeTruthy();
  });

  it('renders the intro with a link to the latest release', () => {
    render(<Downloads />);
    expect(
      screen.getByRole('link', { name: /latest release/i })
    ).toHaveAttribute(
      'href',
      'https://github.com/hieudoanm/open.colors/releases/latest'
    );
  });

  it('renders the CLI section with all platform assets', () => {
    render(<Downloads />);
    expect(screen.getByText('CLI')).toBeInTheDocument();
    const hrefs = screen
      .getAllByRole('link')
      .map((a) => a.getAttribute('href'));
    expect(hrefs).toContain(`${RELEASES}/cli-open-colors-aarch64-apple-darwin`);
    expect(hrefs).toContain(`${RELEASES}/cli-open-colors-x86_64-apple-darwin`);
    expect(hrefs).toContain(
      `${RELEASES}/cli-open-colors-x86_64-unknown-linux-gnu`
    );
    expect(hrefs).toContain(
      `${RELEASES}/cli-open-colors-x86_64-pc-windows-msvc.exe`
    );
  });

  it('renders the editor extensions with install assets', () => {
    render(<Downloads />);
    expect(screen.getByText('Editors Extensions')).toBeInTheDocument();
    const hrefs = screen
      .getAllByRole('link')
      .map((a) => a.getAttribute('href'));
    expect(hrefs).toContain(`${RELEASES}/extension-vscode-colors.vsix`);
    expect(hrefs).toContain(`${RELEASES}/extension-zed-open-colors.tar.gz`);
    expect(hrefs).toContain(`${RELEASES}/extension-jetbrains-open-colors.zip`);
  });

  it('renders the install script', () => {
    render(<Downloads />);
    expect(screen.getByText('Install script')).toBeInTheDocument();
    expect(screen.getByText(/install\.sh/)).toBeInTheDocument();
  });
});
