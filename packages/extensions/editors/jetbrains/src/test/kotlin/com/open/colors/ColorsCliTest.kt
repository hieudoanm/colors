package com.open.colors.idea

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ColorsCliTest {
    @Test
    fun `convert args`() {
        assertEquals(listOf("convert", "#be185d"), ColorsCli.convertArgs("#be185d"))
    }

    @Test
    fun `random args`() {
        assertEquals(listOf("random", "5"), ColorsCli.randomArgs(5))
    }

    @Test
    fun `palette args`() {
        assertEquals(
            listOf("palette", "#be185d", "-s", "analogous", "-n", "5"),
            ColorsCli.paletteArgs(ColorsCli.PaletteSpec("#be185d", "analogous", 5))
        )
    }

    @Test
    fun `palette input defaults`() {
        val spec = ColorsCli.parsePaletteInput("#be185d")!!
        assertEquals("#be185d", spec.color)
        assertEquals("mono", spec.style)
        assertEquals(7, spec.steps)
    }

    @Test
    fun `palette input style and steps`() {
        val spec = ColorsCli.parsePaletteInput("#be185d analogous 5")!!
        assertEquals("#be185d", spec.color)
        assertEquals("analogous", spec.style)
        assertEquals(5, spec.steps)
    }

    @Test
    fun `palette input steps before style`() {
        val spec = ColorsCli.parsePaletteInput("red 5 triadic")!!
        assertEquals("red", spec.color)
        assertEquals("triadic", spec.style)
        assertEquals(5, spec.steps)
    }

    @Test
    fun `palette input rgb with spaces`() {
        val spec = ColorsCli.parsePaletteInput("rgb(190, 24, 93) complementary")!!
        assertEquals("rgb(190, 24, 93)", spec.color)
        assertEquals("complementary", spec.style)
        assertEquals(7, spec.steps)
    }

    @Test
    fun `palette input rejects empty`() {
        assertNull(ColorsCli.parsePaletteInput("   "))
        assertNull(ColorsCli.parsePaletteInput("#fff 999"))
        assertNull(ColorsCli.parsePaletteInput("#fff 0"))
    }

}
