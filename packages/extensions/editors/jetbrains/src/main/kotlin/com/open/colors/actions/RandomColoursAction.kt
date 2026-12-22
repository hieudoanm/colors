package com.open.colors.idea.actions

import com.open.colors.idea.ColorsCli
import com.open.colors.idea.ColorsSettings
import com.intellij.openapi.actionSystem.ActionUpdateThread
import com.intellij.openapi.actionSystem.AnAction
import com.intellij.openapi.actionSystem.AnActionEvent
import com.intellij.openapi.application.ApplicationManager
import com.intellij.openapi.ui.Messages

/** Generates random colours via `open-open-colors random`. */
class RandomColoursAction : AnAction() {

    override fun getActionUpdateThread() = ActionUpdateThread.BGT

    override fun update(e: AnActionEvent) {
        e.presentation.isEnabledAndVisible = true
    }

    override fun actionPerformed(e: AnActionEvent) {
        val project = e.project ?: return
        val raw = Messages.showInputDialog(
            project,
            "How many colours? (1–20)",
            "Colors: Random Colours",
            Messages.getQuestionIcon()
        ) ?: return
        val count = raw.trim().toIntOrNull()?.coerceIn(1, 20)
        if (count == null) {
            Messages.showWarningDialog(project, "Enter a number between 1 and 20", "Colors")
            return
        }
        val result = ColorsProcess.run(ColorsSettings.cliPath, ColorsCli.randomArgs(count))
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
