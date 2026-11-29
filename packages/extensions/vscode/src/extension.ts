import * as vscode from 'vscode';
import { registerCommands } from './commands';
import { ColorHighlighter } from './highlight';
import { ColorsDocumentColorProvider, ColorsHoverProvider } from './providers';
import { loadWasm } from './wasm';

export const activate = (context: vscode.ExtensionContext): void => {
  loadWasm();

  context.subscriptions.push(
    vscode.languages.registerColorProvider(
      { scheme: 'file' },
      new ColorsDocumentColorProvider()
    ),
    vscode.languages.registerHoverProvider(
      { scheme: 'file' },
      new ColorsHoverProvider()
    ),
    new ColorHighlighter()
  );
  registerCommands(context);
};

export const deactivate = (): void => undefined;
