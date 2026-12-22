package com.open.colors.idea

/** Builds `open-colors` CLI argv. Pure — process execution lives in the actions
 * package so this stays unit-testable without spawning processes. */
object ColorsCli {
    private val STYLES = setOf("mono", "analogous", "triadic", "complementary")
    private val MAX_STEPS = 64

    data class PaletteSpec(val color: String, val style: String, val steps: Int)

    fun convertArgs(input: String): List<String> = listOf("convert", input)

    fun randomArgs(count: Int): List<String> = listOf("random", count.toString())

    fun paletteArgs(spec: PaletteSpec): List<String> =
        listOf("palette", spec.color, "-s", spec.style, "-n", spec.steps.toString())

    /** Parses `"#be185d [style] [steps]"` — style and steps may appear in any
     * trailing order, e.g. `"red analogous 5"` or `"red 5 analogous"`. */
    fun parsePaletteInput(raw: String): PaletteSpec? {
        val tokens = raw.trim().split(Regex("\\s+")).filter { it.isNotEmpty() }
        if (tokens.isEmpty()) return null
        var style = "mono"
        var steps = 7
        val rest = tokens.toMutableList()
        while (rest.size > 1) {
            val last = rest.last()
            when {
                last.toIntOrNull() != null -> {
                    val n = last.toInt()
                    if (n !in 1..MAX_STEPS) return null
                    steps = n
                    rest.removeLast()
                }
                last.lowercase() in STYLES -> {
                    style = last.lowercase()
                    rest.removeLast()
                }
                else -> break
            }
        }
        val color = rest.joinToString(" ")
        return if (color.isEmpty()) null else PaletteSpec(color, style, steps)
    }
}
