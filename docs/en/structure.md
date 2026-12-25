# xfetch structure

This directory documents the architecture and programming model of the
`xfetch` core binary (`xfetch-cli/xfetch`). It defines where new code belongs,
maps the current source tree, records the build and release pipeline, and
tracks pending cleanup.

Current baseline: Rust edition 2024, MSRV 1.98.0, `default = ["update"]`.
Guest runtimes are installed as external layers. The WebAssembly runtime lives
in `xfetch-layers/wasm`; the core keeps only the generic
`src/addons/runtime/` seam and does not link a guest engine.

## Chapters

| Chapter | Read it when |
| --- | --- |
| [01 Architecture](structure/01-architecture.md) | You need the architectural constitution, the Target Structure Model, startup and data flow, or security boundaries |
| [02 Code layout](structure/02-code-layout.md) | You need the current module map, TUI structure, platform folder pattern, test layout, or docs layout |
| [03 Build and release](structure/03-build-and-release.md) | You need features, CI gates, release targets, installers, or attributions regeneration |
| [04 Development](structure/04-development.md) | You are adding a module, command, or guest runtime layer and need the checklist, verification commands, or docs rules |
| [05 Candidates and boundaries](structure/05-candidates-and-boundaries.md) | You are paying down debt, cleaning up structure, or working on the core/layer or addon-family boundaries |

## Guides

User and author guides live in [`guides/`](guides/). English is the authoring
source; the Spanish set is under `../es/guides/`, and the bilingual index is
[`docs/README.md`](../README.md).

- Install: [INSTALLATION](guides/INSTALLATION.md),
  [UNINSTALLATION](guides/UNINSTALLATION.md)
- Configure: [CONFIGURATION](guides/CONFIGURATION.md),
  [GEN_CONFIG](guides/GEN_CONFIG.md),
  [submodules_configuration](guides/submodules_configuration.md),
  [LAYOUTS](guides/LAYOUTS.md), [CUSTOM_X](guides/CUSTOM_X.md),
  [THEMES](guides/THEMES.md), [DAEMON](guides/DAEMON.md)
- Use: [CLI](guides/CLI.md)
- Extend: [PLUGINS](guides/PLUGINS.md), [EFFECTS](guides/EFFECTS.md),
  [EXTENSIONS](guides/EXTENSIONS.md), [LAYERS](guides/LAYERS.md),
  [WASM](guides/WASM.md)
- Reference: [ATTRIBUTIONS](guides/ATTRIBUTIONS.md), [BENCHMARKS](guides/BENCHMARKS.md)

## Scope

This map covers the core binary: architecture rules, source layout, build and
release, development workflow, and pending cleanup. Task instructions, flag
reference, and config keys are owned by the guides and the code; they are
linked here, not copied. Known debt and prioritized risks are in
[05 Candidates and boundaries](structure/05-candidates-and-boundaries.md).
