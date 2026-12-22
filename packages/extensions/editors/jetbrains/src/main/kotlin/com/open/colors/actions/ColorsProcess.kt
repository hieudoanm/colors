package com.open.colors.idea.actions

import java.util.concurrent.TimeUnit

/** Runs the `open-colors` CLI and captures combined output. */
object ColorsProcess {
    data class Result(val ok: Boolean, val output: String, val detail: String)

    fun run(cliPath: String, args: List<String>, timeoutSec: Long = 30): Result {
        return try {
            val process = ProcessBuilder(listOf(cliPath) + args)
                .redirectErrorStream(true)
                .start()
            val code = if (process.waitFor(timeoutSec, TimeUnit.SECONDS)) {
                process.exitValue()
            } else {
                process.destroyForcibly()
                -1
            }
            val output = process.inputStream.readBytes().toString(Charsets.UTF_8).trim()
            if (code == 0) {
                Result(true, output, "")
            } else {
                Result(false, output, "open-colors exited with code $code")
            }
        } catch (ex: Exception) {
            Result(
                false,
                "",
                "cannot run '$cliPath': ${ex.message ?: ex.javaClass.simpleName} " +
                    "— set the CLI path in Settings → Tools → open-colors"
            )
        }
    }
}
