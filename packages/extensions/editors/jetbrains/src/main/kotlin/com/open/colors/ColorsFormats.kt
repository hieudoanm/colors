package com.open.colors.idea

/** Pure helpers for locating colour literals and reading `open-open-colors convert`
 * output. No IDE dependencies — unit-tested. */
object ColorsFormats {
    private val COLOR_LITERAL = Regex(
        "#[0-9a-fA-F]{3,8}\\b|\\b(?:rgb|rgba|hsl|hsla|hcl|oklch|cmyk)\\([^)]*\\)"
    )
    private val TABLE_LINE = Regex("^([A-Za-z]+)\\s*:\\s*(.+)$")
    private val NUMBERS = Regex("-?\\d+(?:\\.\\d+)?")
    private val KEEP = setOf("HEX", "RGB", "HSL", "HCL", "OKLCH", "CMYK")

    /** Finds a colour literal in [text] containing [offset], or null. */
    fun findColorAt(text: String, offset: Int): IntRange? {
        if (offset < 0 || offset > text.length) return null
        return COLOR_LITERAL.findAll(text).firstOrNull { it.range.contains(offset) }?.range
    }

    /** Parses the aligned `KEY : value` table printed by `open-open-colors convert`,
     * keeping only the six colour-space rows in order. */
    fun parseConvertOutput(output: String): LinkedHashMap<String, String> {
        val map = LinkedHashMap<String, String>()
        for (line in output.lines()) {
            val m = TABLE_LINE.find(line.trim()) ?: continue
            val key = m.groupValues[1].uppercase()
            if (key in KEEP) map[key] = m.groupValues[2].trim()
        }
        return map
    }

    /** Renders a parsed table row as pasteable notation: HEX/RGB pass
     * through; the `key=value` rows become functional forms. */
    fun toFunctionalNotation(format: String, value: String): String? {
        val nums = NUMBERS.findAll(value).map { it.value }.toList()
        return when (format.uppercase()) {
            "HEX", "RGB" -> value
            "HSL" -> if (nums.size >= 3) "hsl(${nums[0]}, ${nums[1]}%, ${nums[2]}%)" else null
            "HCL" -> if (nums.size >= 3) "hcl(${nums[0]}, ${nums[1]}, ${nums[2]})" else null
            "OKLCH" -> if (nums.size >= 3) "oklch(${nums[0]}, ${nums[1]}, ${nums[2]})" else null
            "CMYK" -> if (nums.size >= 4) "cmyk(${nums[0]}, ${nums[1]}, ${nums[2]}, ${nums[3]})" else null
            else -> null
        }
    }
}
