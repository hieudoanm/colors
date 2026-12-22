package com.open.colors.idea.actions

import com.open.colors.idea.ColorsCli
import com.open.colors.idea.ColorsSettings
import com.intellij.openapi.actionSystem.ActionUpdateThread
import com.intellij.openapi.actionSystem.AnAction
import com.intellij.openapi.actionSystem.AnActionEvent
import com.intellij.openapi.application.ApplicationManager
import com.intellij.openapi.ui.Messages

/** Generates a tonal palette via `open-open-colors palette`. Input is free-form:
 * `#be185d [mono|analogous|triadic|complementary] [steps]`. */
class PaletteAction : AnAction() {

    override fun getActionUpdateThread() = ActionUpdateThread.BGT

    override fun update(e: AnActionEvent) {
        e.presentation.isEnabledAndVisible = true
    }

    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        val raw = Messages.showInputDialog(
            project,
            "Base colour + optional style + steps\n" +
                "e.g. #be185d analogous 5  (styles: mono, analogous, triadic, complementary)",
            "Colors: Generate Palette",
            Messages.getQuestionIcon()
        ) ?: return
        val spec = ColorsCli.parsePaletteInput(raw)
        if (spec == null) {
            Messages.showWarningDialog(project, "Enter a colour, e.g. #be185d analogous 5", "Colors")
            return
        }
        val result = ColorsProcess.run(ColorsSettings.cliPath, ColorsCli.paletteArgs(spec))
        ApplicationManager.getApplication().invokeLater {
            if (result.ok) {
                Messages.showInfoMessage(project, result.output, "Colors")
            } else {
                Messages.showWarningDialog(
                    project,
                    result.detail.ifEmpty { result.output },
                    "Colors"
                )
            }
        }
    }
}
