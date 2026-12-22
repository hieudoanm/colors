# AGENTS.md — `packages/extensions/editors/jetbrains`

JetBrains IDE plugin for open.colors: Kotlin, built with the IntelliJ Platform
Gradle plugin (2.x), modeled on `vectors/packages/extensions/editors/jetbrains`.

Like the Zed extension it contains **no** colour math — the `Colors →`
actions shell out to the `open-colors` CLI (path configurable in
Settings → Tools → open-colors).

## Structure

| Path                                                      | Holds                                                             |
| --------------------------------------------------------- | ----------------------------------------------------------------- |
| `build.gradle.kts`                                        | Kotlin JVM + `org.jetbrains.intellij.platform` + kover            |
| `gradle.properties`                                       | `pluginGroup`/`pluginVersion`                                     |
| `src/main/resources/META-INF/plugin.xml`                  | plugin id `io.github.hieudoanm.open.colors.idea`, actions, config |
| `src/main/kotlin/com/open.colors/idea/ColorsCli.kt`       | pure argv builder + palette input parser (tested)                 |
| `src/main/kotlin/com/open.colors/idea/ColorsFormats.kt`   | pure literal finder + convert-table parser (tested)               |
| `src/main/kotlin/com/open.colors/idea/ColorsSettings*.kt` | `cliPath` persistent setting + UI                                 |
| `src/main/kotlin/com/open.colors/idea/actions/`           | actions + `ColorsProcess` runner (IDE-bound)                      |
| `build/distributions/`                                    | `open-colors-jetbrains-<version>.zip` plugin artifact             |

## Conventions

- IDE target is IntelliJ IDEA Community **2024.3**, Kotlin JVM toolchain 21,
  Gradle wrapper 9.9.x — keep in sync with `vectors`/`mars` extensions.
- Keep `ColorsCli`/`ColorsFormats` free of IntelliJ imports so the kover
  gate (80% line+branch, UI classes excluded) stays meaningful.
- Actions run on `ActionUpdateThread.BGT`; dialogs must be marshalled with
  `invokeLater`; editor writes go through `WriteCommandAction`.
- Run `./gradlew test koverVerify` before committing; `runIde` launches a
  sandbox IDE for manual testing.

## Commands

```bash
./gradlew test koverVerify   # unit tests + 80% coverage gate
./gradlew buildPlugin        # -> build/distributions/open-colors-jetbrains-<version>.zip
./gradlew runIde             # sandbox IDE for manual testing
```

## Validation

`./gradlew test koverVerify` must pass before committing.
