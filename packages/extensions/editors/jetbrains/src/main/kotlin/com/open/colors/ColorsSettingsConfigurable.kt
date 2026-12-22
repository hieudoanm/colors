package com.open.colors.idea

import com.intellij.openapi.options.Configurable
import com.intellij.openapi.options.ConfigurationException
import com.intellij.openapi.ui.TextFieldWithBrowseButton
import com.intellij.ui.components.JBLabel
import com.intellij.util.ui.FormBuilder
import java.awt.BorderLayout
import javax.swing.JComponent
import javax.swing.JPanel

class ColorsSettingsConfigurable : Configurable {
    private val cliPathField = TextFieldWithBrowseButton().apply {
        text = ColorsSettings.cliPath
    }
    private var panel: JPanel? = null

    override fun getDisplayName() = "open-colors"

    override fun createComponent(): JComponent {
        val form = FormBuilder.createFormBuilder()
            .addLabeledComponent(JBLabel("open-colors CLI path:"), cliPathField)
            .addComponentFillVertically(JPanel(), 0)
            .panel
        panel = JPanel(BorderLayout()).apply { add(form, BorderLayout.NORTH) }
        return panel!!
    }

    override fun isModified(): Boolean = cliPathField.text != ColorsSettings.cliPath

    @Throws(ConfigurationException::class)
    override fun apply() {
        ColorsSettings.cliPath = cliPathField.text.trim().ifEmpty { "open-colors" }
    }

    override fun reset() {
        cliPathField.text = ColorsSettings.cliPath
    }

    override fun disposeUIResources() {
        panel = null
    }
}
