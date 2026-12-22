package com.open.colors.idea.actions

import com.open.colors.idea.ColorsCli
import com.open.colors.idea.ColorsFormats
import com.open.colors.idea.ColorsSettings
import com.intellij.openapi.actionSystem.ActionUpdateThread
import com.intellij.openapi.actionSystem.AnAction
import com.intellij.openapi.actionSystem.AnActionEvent
import com.intellij.openapi.actionSystem.CommonDataKeys
import com.intellij.openapi.application.ApplicationManager
import com.intellij.openapi.editor.Editor
import com.intellij.openapi.ide.CopyPasteManager
import com.intellij.openapi.ui.Messages
import com.intellij.openapi.util.TextRange
import com.intellij.openapi.command.WriteCommandAction
import java.awt.datatransfer.StringSelection

/** Converts a colour to every space via `open-open-colors convert` — from a literal
 * under the caret/selection in the editor, or from a prompted input — then
 * copies the chosen notation (and optionally replaces the literal). */
class ConvertColourAction : AnAction() {

    override fun getActionUpdateThread() = ActionUpdateThread.BGT

    override fun update(e: AnActionEvent) {
        e.presentation.isEnabledAndVisible = true
    }

    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        val editor = e.getData(CommonDataKeys.EDITOR)

        var literal: String? = null
        var replaceRange: TextRange? = null
        if (editor != null) {
            val selection = editor.selectionModel
            if (selection.hasSelection()) {
                literal = selection.selectedText
                replaceRange = TextRange(selection.selectionStart, selection.selectionEnd)
            } else {
                val text = editor.document.text
                val hit = ColorsFormats.findColorAt(text, editor.caretModel.offset)
                if (hit != null) {
                    literal = text.substring(hit.first, hit.last + 1)
                    replaceRange = TextRange(hit.first, hit.last + 1)
                }
            }
        }
        if (literal.isNullOrBlank()) {
            literal = Messages.showInputDialog(
                project,
                "Colour — #hex, rgb(), hsl(), hcl(), oklch() or cmyk():",
                "Colors: Convert Colour",
                Messages.getQuestionIcon()
            )?.trim()
            if (literal.isNullOrEmpty()) return
            replaceRange = null
        }

        val input = literal!!
        val result = ColorsProcess.run(ColorsSettings.cliPath, ColorsCli.convertArgs(input))
        if (!result.ok) {
            ApplicationManager.getApplication().invokeLater {
                Messages.showWarningDialog(project, result.detail.ifEmpty { result.output }, "Colors")
            }
            return
        }
        val formats = ColorsFormats.parseConvertOutput(result.output)
        if (formats.isEmpty()) {
            ApplicationManager.getApplication().invokeLater {
                Messages.showWarningDialog(
                    project,
                    "Could not parse open-colors output:\n${result.output}",
                    "Colors"
                )
            }
            return
        }

        val options = formats.map { (k, v) -> "$k — $v" }.toTypedArray()
        ApplicationManager.getApplication().invokeLater {
            val idx = Messages.showChooseDialog(
                project,
                "Convert $input",
                "Colors",
                Messages.getQuestionIcon(),
                options,
                options[0]
            )
            if (idx < 0) return@invokeLater
            val entry = formats.entries.elementAt(idx)
            val notation = ColorsFormats.toFunctionalNotation(entry.key, entry.value)
                ?: entry.value
            CopyPasteManager.getInstance().setContents(StringSelection(notation))
            val range = replaceRange
            if (range != null && editor != null) {
                WriteCommandAction.runWriteCommandAction(project) {
                    editor.document.replaceString(range.startOffset, range.endOffset, notation)
                }
            }
        }
    }
}
