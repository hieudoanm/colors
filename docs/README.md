# colors — Product Specification

Product strategy · Functional requirements · Architecture · Data model ·
Delivery roadmap

> This document is the product-strategy source. The normative implementation set
> is [`00`–`12`](#normative-documents). Where this document and the numbered
> documents disagree on implementation detail, the numbered documents govern.

## Normative documents

| #   | Document                                                 | Governs                                                      |
| --- | -------------------------------------------------------- | ------------------------------------------------------------ |
| 00  | [`00-overview.md`](00-overview.md)                       | Product vision and scope                                     |
| 01  | [`01-requirements.md`](01-requirements.md)               | Functional/non-functional requirements                       |
| 02  | [`02-features.md`](02-features.md)                       | User-visible behaviour                                       |
| 03  | [`03-user-stories.md`](03-user-stories.md)               | User goals and acceptance scenarios                          |
| 04  | [`04-architecture.md`](04-architecture.md)               | Crate boundaries, WASM boundary, workspace graph             |
| 05  | [`05-data-model.md`](05-data-model.md)                   | Color models, palette model, Figma dataset                   |
| 06  | [`06-api-specification.md`](06-api-specification.md)     | CLI commands, flags, JSON contract                           |
| 07  | [`07-ui-ux-design.md`](07-ui-ux-design.md)               | Landing site, `/app` browser tools, editor extensions        |
| 08  | [`08-tech-stack.md`](08-tech-stack.md)                   | Allowed technologies and dependency policy                   |
| 09  | [`09-testing-strategy.md`](09-testing-strategy.md)       | Test layers, fixtures, acceptance criteria                   |
| 10  | [`10-implementation-plan.md`](10-implementation-plan.md) | Phased delivery plan                                         |
| 11  | [`11-deployment.md`](11-deployment.md)                   | CI, releases, GitHub Pages, installers                       |
| 12  | [`12-operations.md`](12-operations.md)                   | Operations: monitoring, security, rollback                   |

---

## 1. Product vision

Color conversion and palette generation, locally — a single static Rust
binary plus a WASM build powering seventeen browser tools on the landing
site's `/app` section, and editor extensions.

## 2. Target users

| Persona            | Primary need                        | Desired outcome                  |
| ------------------ | ----------------------------------- | -------------------------------- |
| Developer/designer | Convert colors, generate palettes   | One offline CLI/WASM tool        |
| Scripting user     | Machine-readable output             | `--json` on every command        |

## 3. Scope and priorities

- **P0** — `convert`/`rgb`/`hsl`/`hcl`/`oklch`/`cmyk`, `palette`,
  `figma`, `random`; static binary; `--json`/`--swatch`.
- **P1** — WASM + browser tools, editor extensions, landing site.

## 4. Functional requirements

See [`01-requirements.md`](01-requirements.md).

## 5. User journeys

### Journey A — Convert a color

1. `colors convert "#ff5733"` → all models + luminance.

### Journey B — Generate a palette

1. `colors palette "#6366f1" -s analogous -n 5` → harmonious palette.

## 6. Application surface

| Surface            | Purpose                                   |
| ------------------ | ----------------------------------------- |
| `colors` CLI       | Static binary, all commands, `--json`     |
| `colors-wasm`      | WASM build → `@colors/wasm` for the site  |
| `packages/landing` | Next.js site + `/app/<slug>` browser tools|
| Editor extensions  | VS Code, Zed, JetBrains                   |

## 7. Technical architecture

See [`04-architecture.md`](04-architecture.md) and [`architecture.md`](architecture.md).

## 8. Current implementation status

All commands implemented; static release binaries for macOS/Linux; CI
publishes `latest` release and deploys the landing page; WASM + 17 browser
tools live.

## 9. Non-functional requirements

See [`01-requirements.md`](01-requirements.md).

## 10. Design and UX

See [`07-ui-ux-design.md`](07-ui-ux-design.md).

## 11. Testing strategy

See [`09-testing-strategy.md`](09-testing-strategy.md).

## 12. Deployment

See [`11-deployment.md`](11-deployment.md) and [`12-operations.md`](12-operations.md).

## 13. Contributing

See [`CONTRIBUTING.md`](../CONTRIBUTING.md) and [`AGENTS.md`](../AGENTS.md).

## 14. License

See [LICENSE](../LICENSE) (MIT).
