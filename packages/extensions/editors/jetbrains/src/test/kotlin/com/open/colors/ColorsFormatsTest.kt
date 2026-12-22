package com.open.colors.idea

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ColorsFormatsTest {
    private val SAMPLE = """
        Input    : #be185d
        HEX      : #BE185D
        RGB      : rgb(190, 24, 93)
        HSL      : h=335.06°, s=77.57%, l=41.96%
        HCL      : h=4.56°, c=64.91, l=41.84
        OKLCH    : L=0.525, C=0.199, H=3.96°
        CMYK     : C=0.0%, M=87.4%, Y=51.1%, K=25.5%
        Luminance: 0.124
    """.trimIndent()

    @Test
    fun `finds hex literal at caret`() {
        val text = "color: #be185d;"
        val range = ColorsFormats.findColorAt(text, 10)!!
        assertEquals("#be185d", text.substring(range.first, range.last + 1))
    }

    @Test
    fun `finds functional literal`() {
        val text = "fill: rgb(190, 24, 93)"
        val range = ColorsFormats.findColorAt(text, 12)!!
        assertEquals("rgb(190, 24, 93)", text.substring(range.first, range.last + 1))
    }

    @Test
    fun `returns null outside literals`() {
        assertNull(ColorsFormats.findColorAt("plain text here", 3))
        assertNull(ColorsFormats.findColorAt("#be185d", 20))
    }

    @Test
    fun `parses convert table keeping six spaces`() {
        val map = ColorsFormats.parseConvertOutput(SAMPLE)
        assertEquals(listOf("HEX", "RGB", "HSL", "HCL", "OKLCH", "CMYK"), map.keys.toList())
        assertEquals("#BE185D", map["HEX"])
        assertEquals("rgb(190, 24, 93)", map["RGB"])
    }

    @Test
    fun `functional notation renders key-value rows`() {
        val map = ColorsFormats.parseConvertOutput(SAMPLE)
        assertEquals("hsl(335.06, 77.57%, 41.96%)", ColorsFormats.toFunctionalNotation("HSL", map["HSL"]!!))
        assertEquals("hcl(4.56, 64.91, 41.84)", ColorsFormats.toFunctionalNotation("HCL", map["HCL"]!!))
        assertEquals("oklch(0.525, 0.199, 3.96)", ColorsFormats.toFunctionalNotation("OKLCH", map["OKLCH"]!!))
        assertEquals("cmyk(0.0, 87.4, 51.1, 25.5)", ColorsFormats.toFunctionalNotation("CMYK", map["CMYK"]!!))
        assertEquals("#BE185D", ColorsFormats.toFunctionalNotation("HEX", map["HEX"]!!))
    }

    @Test
    fun `functional notation returns null on garbage`() {
        assertNull(ColorsFormats.toFunctionalNotation("HSL", "not a table"))
        assertNull(ColorsFormats.toFunctionalNotation("NOPE", "x"))
    }

    @Test
    fun `regex does not match partial words`() {
        assertNull(ColorsFormats.findColorAt("myrgb(1,2,3)ish", 2))
        assertTrue(ColorsFormats.findColorAt("x rgb(1, 2, 3) y", 4) != null)
    }
}
