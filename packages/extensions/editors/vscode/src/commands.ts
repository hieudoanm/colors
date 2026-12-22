import * as vscode from 'vscode';
import { colorAtOffset } from './scan';
import { convert } from './wasm';
import { formatValue } from './providers';

const FORMATS = ['HEX', 'RGB', 'HSL', 'HCL', 'OKLCH', 'CMYK'];

const copy = async (text: string): Promise<void> => {
  await vscode.env.clipboard.writeText(text);
  void vscode.window.showInformationMessage(`Copied ${text}`);
};

const pickFormat = async (
  conv: { hex: string } & Parameters<typeof formatValue>[0]
): Promise<void> => {
  const picked = await vscode.window.showQuickPick(
    FORMATS.map((f) => ({
      label: f,
      description: formatValue(conv, f),
      value: formatValue(conv, f),
    })),
    { placeHolder: `Conversions for ${conv.hex}` }
  );
  if (picked) await copy(picked.value);
};

export const registerCommands = (context: vscode.ExtensionContext): void => {
  context.subscriptions.push(
    vscode.commands.registerCommand(
      'open-colors.copyValue',
      async (text: string) => {
        await copy(text);
      }
    ),
    vscode.commands.registerCommand('open-colors.convert', async () => {
      const editor = vscode.window.activeTextEditor;
      if (!editor) return;
      const doc = editor.document;
      const offset = doc.offsetAt(editor.selection.active);
      const found = colorAtOffset(doc.getText(), offset);
      if (found) {
        await pickFormat(found.conv);
        return;
      }
      const input = await vscode.window.showInputBox({
        prompt:
          'Colour to convert (#hex, rgb(), hsl(), hcl(), oklch(), cmyk())',
        placeHolder: '#be185d',
      });
      if (!input) return;
      const conv = convert(input);
      if (!conv) {
        void vscode.window.showErrorMessage(`Unrecognised colour: ${input}`);
        return;
      }
      await pickFormat(conv);
    })
  );
};
