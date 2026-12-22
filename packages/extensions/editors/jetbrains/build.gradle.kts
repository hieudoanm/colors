import org.jetbrains.intellij.platform.gradle.IntelliJPlatformType

plugins {
    kotlin("jvm") version "2.5.0"
    id("org.jetbrains.intellij.platform") version "2.20.1"
    id("org.jetbrains.kotlinx.kover") version "0.9.11"
}

group = "io.github.hieudoanm.open.colors.idea"
version = "0.0.1"

repositories {
    mavenCentral()
    intellijPlatform {
        defaultRepositories()
    }
}

kotlin {
    jvmToolchain(21)
}

dependencies {
    intellijPlatform {
        create(IntelliJPlatformType.IntellijIdeaCommunity, "2024.3")
    }
    testImplementation("junit:junit:4.13.2")
}

tasks.test {
    useJUnit()
}

// Coverage is gated on the pure-Kotlin helpers (ColorsCli, ColorsFormats);
// IDE-bound classes (settings, actions, process runner) require the IDE
// test framework and are excluded from the gate.
kover {
    reports {
        filters {
            excludes {
                classes(
                    "com.open.colors.idea.actions.*",
                    "com.open.colors.idea.ColorsSettings*",
                )
            }
        }
        verify {
            rule {
                minBound(80, coverageUnits = kotlinx.kover.gradle.plugin.dsl.CoverageUnit.LINE)
                minBound(80, coverageUnits = kotlinx.kover.gradle.plugin.dsl.CoverageUnit.BRANCH)
            }
        }
    }
}

intellijPlatform {
    pluginConfiguration {
        id = "io.github.hieudoanm.open.colors.idea"
        name = "open-colors"
        version = "0.0.1"
        description = """
            Convert colours and generate palettes with the open-colors CLI.

            Convert a colour literal under the caret to every space,
            prompt for any colour input, or generate tonal palettes.
            Runs the `open-colors` CLI.
        """.trimIndent()
        vendor {
            name = "hieudoanm"
        }
    }
}
