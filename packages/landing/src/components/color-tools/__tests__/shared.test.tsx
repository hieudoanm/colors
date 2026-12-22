import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import {
  ColorField,
  CopyButton,
  CopyRow,
  hslToHex,
  SectionLabel,
  Slider,
  Swatch,
  WasmGate,
} from '../shared';

const wasmMocks = vi.hoisted(() => ({
  init: vi.fn(() => Promise.resolve()),
  ensureWasm: vi.fn(() => Promise.resolve()),
  convert: vi.fn(() =>
    JSON.stringify({
      input: 'hsl(10,20%,30%)',
      hex: '#3D4A57',
      rgb: { r: 61, g: 74, b: 87 },
      hsl: { h: 210, s: 17, l: 29 },
      hsv: { h: 210, s: 30, v: 34 },
      hcl: { h: 250, c: 10, l: 30 },
      oklch: { l: 0.3, c: 0.02, h: 250 },
      cmyk: { c: 30, m: 15, y: 0, k: 66 },
      luminance: 0.06,
    })
  ),
}));

vi.mock('@open.colors/wasm', () => ({
  default: wasmMocks.init,
  init: wasmMocks.init,
  convert: wasmMocks.convert,
}));

vi.mock('@/app/app/shared', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/app/app/shared')>();
  return { ...actual, ensureWasm: wasmMocks.ensureWasm };
});

describe('CopyButton', () => {
  it('copies text and shows the copied state', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal('navigator', { clipboard: { writeText } });
    render(<CopyButton text="#fff" label="Copy it" />);
    fireEvent.click(screen.getByRole('button', { name: 'Copy Copy it' }));
    await vi.waitFor(() =>
      expect(screen.queryByText('Copy it')).not.toBeInTheDocument()
    );
    expect(writeText).toHaveBeenCalledWith('#fff');
  });
});

describe('CopyRow', () => {
  it('renders label, value, swatch and copy button', () => {
    render(<CopyRow label="HEX" value="#ABCDEF" swatch="#ABCDEF" />);
    expect(screen.getByText('HEX')).toBeInTheDocument();
    expect(screen.getByText('#ABCDEF')).toBeInTheDocument();
  });
});

describe('Swatch', () => {
  it('renders a copyable chip', () => {
    render(<Swatch hex="#123456" rgb={{ r: 18, g: 52, b: 86 }} />);
    expect(
      screen.getByRole('button', { name: 'Copy #123456' })
    ).toBeInTheDocument();
    expect(screen.getByText('18,52,86')).toBeInTheDocument();
  });
});

describe('ColorField', () => {
  it('commits a parsed colour on blur', () => {
    const onChange = vi.fn();
    render(<ColorField label="Pick" value="#6366f1" onChange={onChange} />);
    fireEvent.change(screen.getByLabelText('Pick value'), {
      target: { value: 'rgb(1,2,3)' },
    });
    fireEvent.blur(screen.getByLabelText('Pick value'));
    expect(onChange).toHaveBeenCalledWith('#3D4A57');
  });

  it('updates via the colour picker', () => {
    const onChange = vi.fn();
    render(<ColorField label="Pick" value="#6366f1" onChange={onChange} />);
    fireEvent.change(screen.getByLabelText('Pick color picker'), {
      target: { value: '#ff0000' },
    });
    expect(onChange).toHaveBeenCalledWith('#ff0000');
  });
});

describe('Slider', () => {
  it('renders label, value and fires onChange', () => {
    const onChange = vi.fn();
    render(
      <Slider
        label="Hue"
        value={10}
        max={360}
        format={(v) => `${v}°`}
        onChange={onChange}
      />
    );
    const input = screen.getByLabelText('Hue');
    fireEvent.change(input, { target: { value: '120' } });
    expect(onChange).toHaveBeenCalledWith(120);
    expect(screen.getByText('10°')).toBeInTheDocument();
  });
});

describe('WasmGate', () => {
  it('shows a spinner then renders children', async () => {
    render(
      <WasmGate>
        <div>ready content</div>
      </WasmGate>
    );
    expect(screen.getByText(/Loading WebAssembly/)).toBeInTheDocument();
    await vi.waitFor(() =>
      expect(screen.getByText('ready content')).toBeInTheDocument()
    );
  });

  it('shows an error when init fails', async () => {
    wasmMocks.ensureWasm.mockRejectedValueOnce(new Error('wasm boom'));
    render(
      <WasmGate>
        <div>never</div>
      </WasmGate>
    );
    await vi.waitFor(() =>
      expect(screen.getByText(/wasm boom/)).toBeInTheDocument()
    );
  });
});

describe('hslToHex / SectionLabel', () => {
  it('converts via wasm and formats section labels', () => {
    expect(hslToHex(210, 17, 29)).toBe('#3D4A57');
    render(<SectionLabel>Heading</SectionLabel>);
    expect(screen.getByText('Heading')).toBeInTheDocument();
  });
});
