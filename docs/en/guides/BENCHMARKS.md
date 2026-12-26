# Benchmarks — macOS 27.3 (26C62), Apple M4

[Español](../../es/guides/BENCHMARKS.md)

*macOS 27.3 (26C62) · Apple M4 (10 cores) · 16 GiB · 2026-12-25. Times in ms, RSS in MiB; medians. JSON workloads: 30 runs with 3 warm-ups (fastfetch `--logo none`).*

## xfetch vs fastfetch

| Workload | xfetch | fastfetch | Ratio (xfetch/fastfetch) | xfetch RSS | fastfetch RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| `--version` | 4.43 | 4.56 | 0.97x | 8.8 | 4.4 |
| Minimal JSON (OS + kernel) | 4.43 | 4.49 | 0.99x | 9.8 | 4.9 |
| Light JSON (12 modules) | 5.19 | 35.03 | **0.15x (6.7x faster)** | 10.1 | 8.7 |
| Packages only JSON | 4.62 | 4.59 | 1.01x | 9.9 | 4.7 |
| Hardware JSON (10 modules) | 7.38 | 16.07 | **0.46x (2.2x faster)** | 11.8 | 32.3 |
| Common JSON (16 modules) | 7.67 | 45.55 | **0.17x (5.9x faster)** | 12.1 | 33.8 |
| Default JSON | 7.49 | 44.65 | **0.17x (6.0x faster)** | 11.9 | 34.3 |
| Default human output | 12.48 | 45.83 | **0.27x (3.7x faster)** | 12.1 | 34.1 |
| `--help` | 4.53 | 4.39 | 1.03x | 8.9 | 4.5 |
| Minimal human output | 9.53 | 4.55 | 2.09x | 10.0 | 4.8 |

## Per-probe latency (median, one module per process)

| Probe | xfetch | fastfetch | Probe | xfetch | fastfetch |
| --- | ---: | ---: | --- | ---: | ---: |
| `os` | 4.66 | 4.58 | `packages` | 4.83 | 4.57 |
| `kernel` | 4.47 | 4.76 | `uptime` | 4.58 | 4.74 |
| `host` | 4.76 | 4.35 | `datetime` | 4.60 | 4.60 |
| `cpu` | 4.77 | 4.58 | `local_ip` | 5.08 | 4.55 |
| `gpu` | 4.91 | 15.53 | `shell` | 4.59 | 4.42 |
| `memory` | 4.78 | 4.73 | `terminal` | 4.48 | 4.18 |
| `swap` | 4.53 | 4.38 | `wm` | 4.41 | 34.25 |
| `disk` | 6.78 | 4.74 | `battery` | 4.82 | 5.12 |

## All fetch tools (default human output)

| Tool | Version | Command / flags | Median | Mean | p95 | RSS | Installed |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| pfetch-rs | 3.1.1 | `pfetch --no-color` | 3.47 | 3.47 | 3.62 | 4.3 | 1.5 MB |
| xfetch | 1.0.7 | `xfetch` | 12.75 | 12.72 | 13.22 | 12.2 | 11.3 MB |
| nerdfetch | 8.5.5 | `nerdfetch` | 36.03 | 36.58 | 36.28 | 2.2 | 32 KB |
| macchina | 6.4.0 | `macchina` | 36.26 | 37.01 | 40.16 | 8.7 | 1.7 MB |
| fastfetch | 2.68.1 | `fastfetch --logo none` | 46.16 | 48.25 | 50.78 | 34.1 | 1.8 MB |
| screenfetch | 3.9.9 | `screenfetch -n -N` | 527.19 | 534.38 | 551.38 | 31.9 | 344 KB |
| hyfetch | 2.1.1 | `hyfetch -C <config>` (neofetch backend) | 5610.95 | 5590.78 | 5660.61 | 59.9 | 12 MB |

## Footprint

| Artifact | Release size | Crates / packages |
| --- | ---: | --- |
| xfetch core 1.0.7 | 11,322,576 B (11.32 MB / 10.80 MiB) | 152 unique crates; 219 Cargo.lock packages |
| fastfetch 2.68.1 | 1,405,520 B (1.41 MB / 1.34 MiB) | Homebrew binary |

*Tool table: 10 runs with 2 warm-ups; flags shown above; module sets and logos differ between tools. `--no-cache` default JSON: 23.47 ms. Neofetch not installed.*

# Benchmarks — Windows 11 Pro (26300), x86_64 (QEMU VM)

*Windows 11 Pro (26300) · Intel Core i7-14650HX (8 cores / 16 threads) · 32 GiB · QEMU VM · 2026-12-25. Times in ms, RSS in MiB (peak working set); medians. JSON workloads: 30 runs with 3 warm-ups (fastfetch `--logo none`). Package cache warm (see footnote).*

Reproduce with `powershell -File scripts/bench-windows.ps1` (or `pwsh`). Windows module sets: Minimal `os,kernel`; Light `os,kernel,hostname,uptime,packages,shell,terminal,cpu,gpu,memory,disk,battery`; Packages `packages`; Hardware `cpu,gpu,memory,swap,disk,battery,cpu:caches,memory:hardware,disk:devices,displays`; Common `os,kernel,hostname,uptime,packages,shell,terminal,cpu,gpu,memory,swap,disk,battery,local_ip,datetime,user`; Default = built-in defaults with an isolated `XDG_CONFIG_HOME` (no user config).

## xfetch vs fastfetch

| Workload | xfetch | fastfetch | Ratio (xfetch/fastfetch) | xfetch RSS | fastfetch RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| `--version` | 39.78 | 32.90 | 1.21x | 11.5 | 9.9 |
| Minimal JSON (OS + kernel) | 41.51 | 36.92 | 1.12x | 11.5 | 10.2 |
| Light JSON (12 modules) | 44.87 | 43.55 | 1.03x | 11.5 | 11.0 |
| Packages only JSON | 42.80 | 34.80 | 1.23x | 11.5 | 10.1 |
| Hardware JSON (10 modules) | 64.52 | 41.55 | 1.55x | 13.0 | 10.9 |
| Common JSON (16 modules) | 46.65 | 47.81 | 0.98x | 11.5 | 11.5 |
| Default JSON | 45.90 | 48.04 | 0.96x | 11.6 | 11.4 |
| Default human output | 45.85 | 47.05 | 0.97x | 11.5 | 11.4 |
| `--help` | 37.33 | 40.12 | 0.93x | 11.6 | 10.0 |
| Minimal human output | 42.36 | 36.13 | 1.17x | 11.6 | 10.2 |

## Per-probe latency (median, one module per process)

| Probe | xfetch | fastfetch | Probe | xfetch | fastfetch |
| --- | ---: | ---: | --- | ---: | ---: |
| `os` | 41.58 | 38.43 | `packages` | 40.28 | 33.97 |
| `kernel` | 40.65 | 33.81 | `uptime` | 43.13 | 35.55 |
| `host` | 41.34 | 32.96 | `datetime` | 41.25 | 34.95 |
| `cpu` | 42.11 | 33.80 | `local_ip` | 44.97 | 35.19 |
| `gpu` | 41.65 | 36.14 | `shell` | 41.72 | 33.18 |
| `memory` | 41.90 | 33.57 | `terminal` | 40.80 | 34.52 |
| `swap` | 41.61 | 34.10 | `wm` | 40.58 | 34.94 |
| `disk` | 45.08 | 36.05 | `battery` | 42.61 | 33.84 |

## All fetch tools (default human output)

| Tool | Version | Command / flags | Median | Mean | p95 | RSS | Installed |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| sysfetchme | 1.0.0 | `sysfetchme` | 25.44 | 26.06 | 30.32 | 6.7 | 0.18 MB |
| fastfetch | 2.73.1 | `fastfetch --logo none` | 45.78 | 45.89 | 47.25 | 11.4 | 2.15 MB |
| xfetch | 1.0.7 | `xfetch` | 46.30 | 47.06 | 53.67 | 11.6 | 10.26 MB |
| neofetch-win | 1.3.1 | `neofetch` | 55.79 | 56.60 | 62.85 | 7.7 | 0.06 MB |
| horizonfetch | 0.35-2 | `horizonfetch` | 76.13 | 79.96 | 105.72 | 13.3 | 0.50 MB |
| wretch | 1.4.1 | `wretch` | 676.04 | 690.50 | 805.47 | 15.5 | 0.95 MB |
| BinaryFetch | 1.8 | `BinaryFetch` | 1003.56 | 1017.14 | 1115.71 | 21.2 | 1.68 MB |
| starfetch | 0.2.4 | `starfetch` | 3641.25 | 3653.39 | 3785.66 | 21.3 | 0.85 MB |
| fullfetch | 3.2.2 | `fullfetch` | 4031.17 | 4046.93 | 4219.60 | 19.5 | 10.76 MB |

## Footprint

| Artifact | Release size | Crates / packages |
| --- | ---: | --- |
| xfetch core 1.0.7 | 10,757,632 B (10.26 MB / 10.26 MiB) | 162 unique crates (cargo tree); 219 Cargo.lock packages |
| fastfetch 2.73.1 | 2,252,600 B (2.15 MB / 2.15 MiB) | winget binary |

*JSON workloads: 30 runs with 3 warm-ups (fastfetch `--logo none`). Tool table: 10 runs with 2 warm-ups; flags shown above; module sets and logos differ between tools. `--no-cache` default JSON: 1329.72 ms (cold package probe).*

*Windows notes: default runs use the 300 s package cache primed before the run; `--no-cache` (or an expired cache) runs `winget list --source winget` and Scoop detection (filesystem count, `scoop list` fallback). All comparison tools were installed with winget (`Fastfetch-cli.Fastfetch`, `nepnep.neofetch-win`, `Horizon.Horizonfetch`, `Buct0r.fullfetch`, `Linus-Shyu.StarFetch`, `BinaryFetch-CLI.BinaryFetch`, `TheSillyBoi.Wretch`, `myselfrxvi.sysfetchme`); macchina, pfetch-rs, nerdfetch and hyfetch are not available in winget. Default human output uses the built-in fallback logo for xfetch and `--logo none` for fastfetch. The xfetch numbers include the Windows backend optimizations in `rscluster/sinf` (`update/optimization`), pinned through the `sinf` entry in `Cargo.lock`.*

# Benchmarks — X Linux (rolling), x86_64

*X Linux (rolling) · Intel Core i7-14650HX (24 threads) · 93.89 GiB · 2026-12-26. Times in ms, RSS in MiB; medians. JSON workloads: 30 runs with 3 warm-ups (fastfetch `--logo none`). Isolated `HOME`/XDG config, warm package cache (see footnote).*

Reproduce with `bash scripts/bench-linux.sh` (requires a C compiler for the timing/RSS harness and fastfetch). Linux module sets: Minimal `os,kernel`; Light `os,kernel,hostname,uptime,packages,shell,terminal,cpu,gpu,memory,disk,battery`; Packages `packages`; Hardware `cpu,gpu,memory,swap,disk,battery,cpu:caches,memory:hardware,disk:devices,displays`; Common `os,kernel,hostname,uptime,packages,shell,terminal,cpu,gpu,memory,swap,disk,battery,local_ip,datetime,user`; Default = built-in defaults with isolated `HOME`/XDG (no user config).

## xfetch vs fastfetch

| Workload | xfetch | fastfetch | Ratio (xfetch/fastfetch) | xfetch RSS | fastfetch RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| `--version` | 2.17 | 2.02 | 1.07x | 4.4 | 3.3 |
| Minimal JSON (OS + kernel) | 4.46 | 2.19 | 2.04x | 8.8 | 3.7 |
| Light JSON (12 modules) | 8.74 | 6.64 | 1.32x | 10.0 | 4.4 |
| Packages only JSON | 4.27 | 2.34 | 1.83x | 8.9 | 3.9 |
| Hardware JSON (10 modules) | 18.92 | 15.23 | 1.24x | 9.9 | 4.3 |
| Common JSON (16 modules) | 9.16 | 7.03 | 1.30x | 9.9 | 4.5 |
| Default JSON | 8.54 | 22.02 | **0.39x (2.6x faster)** | 10.0 | 9.2 |
| Default human output | 9.18 | 18.78 | **0.49x (2.0x faster)** | 10.0 | 9.2 |
| `--help` | 3.81 | 2.17 | 1.75x | 6.3 | 3.5 |
| Minimal human output | 4.39 | 2.15 | 2.04x | 9.0 | 3.8 |

## Per-probe latency (median, one module per process)

| Probe | xfetch | fastfetch | Probe | xfetch | fastfetch |
| --- | ---: | ---: | --- | ---: | ---: |
| `os` | 4.26 | 2.17 | `packages` | 4.32 | 2.38 |
| `kernel` | 4.46 | 2.17 | `uptime` | 4.91 | 2.23 |
| `hostname` | 4.45 | 2.29 | `datetime` | 4.83 | 2.13 |
| `cpu` | 6.26 | 4.58 | `local_ip` | 4.88 | 2.52 |
| `gpu` | 8.80 | 2.69 | `shell` | 4.30 | 2.60 |
| `memory` | 6.19 | 2.28 | `terminal` | 4.45 | 2.31 |
| `swap` | 5.96 | 2.48 | `wm` | 4.57 | 7.28 |
| `disk` | 4.94 | 2.58 | `battery` | 4.95 | 2.99 |

## All fetch tools (default human output)

| Tool | Version | Command / flags | Median | Mean | p95 | RSS | Installed |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| pfetch-rs | 3.1.1 | `pfetch --no-color` | 3.63 | 3.57 | 4.04 | 4.4 | 2.00 MB |
| xfetch | 1.0.7 | `xfetch` | 8.60 | 8.62 | 9.58 | 10.1 | 14.26 MB |
| fastfetch | 2.72.0 | `fastfetch --logo none` | 32.42 | 44.80 | 96.39 | 9.1 | 1.92 MB |
| uwufetch | 2.1 | `uwufetch` | 48.45 | 50.17 | 77.03 | 13.4 | 0.03 MB |
| macchina | 6.4.0 | `macchina` | 51.69 | 52.13 | 57.73 | 15.3 | 2.98 MB |
| hyfetch | 2.1.1 | `hyfetch -C <config> -p rainbow -m 8bit -b fastfetch` | 128.14 | 129.63 | 145.51 | 9.2 | 3.52 MB |
| screenfetch | 3.9.9 | `screenfetch -n -N` | 1537.90 | 1551.86 | 1741.16 | 29.8 | 0.25 MB |

## Footprint

| Artifact | Release size | Crates / packages |
| --- | ---: | --- |
| xfetch core 1.0.7 | 14952880 B (14.26 MB / 14.26 MiB) | 140 unique crates (cargo tree); 219 Cargo.lock packages |
| fastfetch 2.72.0 | 2009176 B (1.92 MB / 1.92 MiB) | system binary |

*JSON workloads: 30 runs with 3 warm-ups (fastfetch `--logo none`). Tool table: 10 runs with 2 warm-ups; flags shown above; module sets and logos differ between tools. `--no-cache` default JSON: 11.58 ms (cold package probe).*

*Linux notes: the harness isolates `HOME`, `XDG_CONFIG_HOME`, `XDG_CACHE_HOME`, `XDG_DATA_HOME` and `XDG_STATE_HOME` and primes the 300 s package cache before the runs. Benchmarks ran on the shared X Linux host while background desktop/QEMU load was present; compare ratios rather than absolute milliseconds across machines. `fastfetch` is installed; `pfetch-rs`, `macchina`, `screenfetch`, `hyfetch` and `uwufetch` were run from locally extracted Arch packages in a temporary sandbox (no system installation, `hyfetch` with a minimal config and `fastfetch` backend, `uwufetch` with its extracted library/data path); `neofetch`, `nerdfetch` and `pfetch` are not in the official repositories. Default human output uses the built-in fallback logo for xfetch and `--logo none` for fastfetch. Hardware JSON uses the section-selective `sinf::hardware::HardwareRefreshKind` path for opt-in inventory modules. The xfetch numbers include the Linux GPU, local-address, package, UI terminal-size and CLI startup optimizations via the additive `sinf` APIs and `split/wasm-refact` edge modules.*
