package com.open.colors.idea

import com.intellij.openapi.application.ApplicationManager
import com.intellij.openapi.components.PersistentStateComponent
import com.intellij.openapi.components.State
import com.intellij.openapi.components.Storage

@State(name = "ColorsSettings", storages = [Storage("open-colors.xml")])
class ColorsSettings : PersistentStateComponent<ColorsSettings> {
    var cliPath: String = "open-colors"

    override fun getState(): ColorsSettings = this
    override fun loadState(state: ColorsSettings) {
        cliPath = state.cliPath
    }

    companion object {
        val instance: ColorsSettings
            get() = ApplicationManager.getApplication().getService(ColorsSettings::class.java)

        var cliPath: String
            get() = instance.cliPath
            set(value) {
                instance.cliPath = value
            }
    }
}
