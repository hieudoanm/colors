import * as vscode from 'vscode';
import { colorAtOffset, findColors } from './scan';
import type { Conversion } from './types';

const FORMATS: { label: string; value: (c: Conversion) => string }[] = [
  { label: 'HEX', value: (c) => c.hex },
  {
    label: 'RGB',
    value: (c) => `rgb(${c.rgb.r}, ${c.rgb.g}, ${c.rgb.b})`,
  },
  {
    label: 'HSL',
    value: (c) =>
      `hsl(${c.hsl.h.toFixed(2)}, ${c.hsl.s.toFixed(2)}%, ${c.hsl.l.toFixed(2)}%)`,
  },
  {
    label: 'HCL',
    value: (c) =>
      `hcl(${c.hcl.h.toFixed(2)}, ${c.hcl.c.toFixed(2)}, ${c.hcl.l.toFixed(2)})`,
  },
  {
    label: 'OKLCH',
    value: (c) =>
      `oklch(${c.oklch.l.toFixed(3)}, ${c.oklch.c.toFixed(3)}, ${c.oklch.h.toFixed(2)})`,
  },
  {
    label: 'CMYK',
    value: (c) =>
      `cmyk(${c.cmyk.c.toFixed(1)}%, ${c.cmyk.m.toFixed(1)}%, ${c.cmyk.y.toFixed(1)}%, ${c.cmyk.k.toFixed(1)}%)`,
  },
];

export const formatValue = (conv: Conversion, label: string): string =>
  FORMATS.find((f) => f.label === label)?.value(conv) ?? conv.hex;

export class ColorsDocumentColorProvider
  implements vscode.DocumentColorProvider
{
  provideDocumentColors(
    document: vscode.TextDocument
  ): vscode.ColorInformation[] {
    return findColors(document.getText()).map((found) => ({
      range: new vscode.Range(
        document.positionAt(found.start),
        document.positionAt(found.end)
      ),
      color: new vscode.Color(
        found.conv.rgb.r / 255,
        found.conv.rgb.g / 255,
        found.conv.rgb.b / 255,
        1
      ),
    }));
  }

  provideColorPresentations(
    color: vscode.Color,
    context: { range: vscode.Range },
    token: vscode.CancellationToken
  ): vscode.ColorPresentation[] | undefined {
    if (token.isCancellationRequested) return undefined;
    const document = vscode.window.activeTextEditor?.document;
    if (!document) return undefined;
    const found = colorAtOffset(
      document.getText(),
      document.offsetAt(context.range.start)
    );
    if (!found) return undefined;
    return FORMATS.map((f) => {
      const value = f.value(found.conv);
      return {
        label: `${f.label}: ${value}`,
        textEdit: vscode.TextEdit.replace(context.range, value),
      };
    });
  }
}

export class ColorsHoverProvider implements vscode.HoverProvider {
  provideHover(
    document: vscode.TextDocument,
    position: vscode.Position
  ): vscode.Hover | undefined {
    if (
      !vscode.workspace
        .getConfiguration('open-colors')
        .get<boolean>('hover.enabled', true)
    ) {
      return undefined;
    }
    const found = colorAtOffset(
      document.getText(),
      document.offsetAt(position)
    );
    if (!found) return undefined;
    const c = found.conv;
    const md = new vscode.MarkdownString(undefined, true);
    md.isTrusted = true;
    md.supportHtml = true;
    md.appendMarkdown(`**${c.hex}** — \`${found.raw}\`\n\n`);
    md.appendMarkdown('| Space | Value |\n| --- | --- |\n');
    for (const f of FORMATS) {
      md.appendMarkdown(`| ${f.label} | \`${f.value(c)}\` |\n`);
    }
    md.appendMarkdown(
      `\nLuminance: \`${c.luminance.toFixed(4)}\` · ` +
        `[Copy HEX](command:open-colors.copyValue?${encodeURIComponent(
          JSON.stringify([c.hex])
        )})`
    );
    return new vscode.Hover(md, foundRange(document, found));
  }
}

const foundRange = (
  document: vscode.TextDocument,
  found: { start: number; end: number }
): vscode.Range =>
  new vscode.Range(
    document.positionAt(found.start),
    document.positionAt(found.end)
  );
