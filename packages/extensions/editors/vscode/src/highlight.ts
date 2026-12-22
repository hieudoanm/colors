import * as vscode from 'vscode';
import { findColors } from './scan';

const ALPHA = 0.16;

export class ColorHighlighter {
  private readonly decorationCache = new Map<
    string,
    vscode.TextEditorDecorationType
  >();
  private readonly subscriptions: vscode.Disposable[] = [];
  private timer: NodeJS.Timeout | undefined;

  constructor() {
    this.subscriptions.push(
      vscode.window.onDidChangeActiveTextEditor(() => this.refresh()),
      vscode.window.onDidChangeTextEditorSelection(() => this.refresh()),
      vscode.workspace.onDidChangeTextDocument((e) => {
        if (e.document === vscode.window.activeTextEditor?.document) {
          this.scheduleRefresh();
        }
      }),
      vscode.workspace.onDidChangeConfiguration((e) => {
        if (e.affectsConfiguration('open-colors.highlight')) this.refresh();
      })
    );
    this.refresh();
  }

  private scheduleRefresh = (): void => {
    if (this.timer) clearTimeout(this.timer);
    this.timer = setTimeout(() => this.refresh(), 150);
  };

  refresh = (): void => {
    const editor = vscode.window.activeTextEditor;
    const enabled = vscode.workspace
      .getConfiguration('open-colors')
      .get<boolean>('highlight.enabled', true);
    if (!editor || !enabled) {
      for (const visible of vscode.window.visibleTextEditors) {
        for (const type of this.decorationCache.values()) {
          visible.setDecorations(type, []);
        }
      }
      return;
    }
    const text = editor.document.getText();
    const byColor = new Map<string, vscode.Range[]>();
    for (const found of findColors(text)) {
      const { r, g, b } = found.conv.rgb;
      const key = `${r},${g},${b}`;
      const ranges = byColor.get(key) ?? [];
      ranges.push(
        new vscode.Range(
          editor.document.positionAt(found.start),
          editor.document.positionAt(found.end)
        )
      );
      byColor.set(key, ranges);
    }
    for (const [key, ranges] of byColor) {
      editor.setDecorations(this.typeFor(key), ranges);
    }
    this.clearUnused(byColor);
  };

  private typeFor(key: string): vscode.TextEditorDecorationType {
    const cached = this.decorationCache.get(key);
    if (cached) return cached;
    const type = vscode.window.createTextEditorDecorationType({
      backgroundColor: this.colorWithAlpha(key),
      borderRadius: '2px',
    });
    this.decorationCache.set(key, type);
    return type;
  }

  private colorWithAlpha(key: string): vscode.ThemeColor | string {
    const [r, g, b] = key.split(',').map(Number);
    const toHex = (n: number): string =>
      Math.round(n).toString(16).padStart(2, '0');
    return `#${toHex(r)}${toHex(g)}${toHex(b)}${Math.round(ALPHA * 255)
      .toString(16)
      .padStart(2, '0')}`;
  }

  private clearUnused(active: Map<string, vscode.Range[]>): void {
    for (const [key, type] of this.decorationCache) {
      if (!active.has(key)) {
        type.dispose();
        this.decorationCache.delete(key);
      }
    }
  }

  dispose(): void {
    if (this.timer) clearTimeout(this.timer);
    for (const type of this.decorationCache.values()) type.dispose();
    this.decorationCache.clear();
    for (const sub of this.subscriptions) sub.dispose();
  }
}
