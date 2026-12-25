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
| `--version` | 40.74 | 36.43 | 1.12x | 11.5 | 9.9 |
| Minimal JSON (OS + kernel) | 40.87 | 36.78 | 1.11x | 11.6 | 10.2 |
| Light JSON (12 modules) | 45.34 | 43.70 | 1.04x | 11.6 | 11.0 |
| Packages only JSON | 41.10 | 35.23 | 1.17x | 11.5 | 10.1 |
| Hardware JSON (10 modules) | 66.11 | 42.41 | 1.56x | 13.0 | 10.9 |
| Common JSON (16 modules) | 52.44 | 47.26 | 1.11x | 12.4 | 11.5 |
| Default JSON | 46.27 | 48.13 | 0.96x | 11.5 | 11.4 |
| Default human output | 45.83 | 47.09 | 0.97x | 11.5 | 11.4 |
| `--help` | 36.93 | 39.66 | 0.93x | 11.6 | 10.0 |
| Minimal human output | 42.62 | 36.95 | 1.15x | 11.6 | 10.2 |

## Per-probe latency (median, one module per process)

| Probe | xfetch | fastfetch | Probe | xfetch | fastfetch |
| --- | ---: | ---: | --- | ---: | ---: |
| `os` | 40.95 | 36.63 | `packages` | 41.07 | 36.25 |
| `kernel` | 40.81 | 33.77 | `uptime` | 41.46 | 36.68 |
| `host` | 41.33 | 34.56 | `datetime` | 42.45 | 36.26 |
| `cpu` | 41.03 | 34.28 | `local_ip` | 52.86 | 35.90 |
| `gpu` | 41.88 | 35.47 | `shell` | 41.86 | 34.85 |
| `memory` | 43.29 | 34.97 | `terminal` | 41.62 | 36.34 |
| `swap` | 44.13 | 34.92 | `wm` | 41.69 | 35.46 |
| `disk` | 44.96 | 38.40 | `battery` | 42.13 | 34.81 |

## All fetch tools (default human output)

| Tool | Version | Command / flags | Median | Mean | p95 | RSS | Installed |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| sysfetchme | 1.0.0 | `sysfetchme` | 25.76 | 25.85 | 27.91 | 6.7 | 0.18 MB |
| xfetch | 1.0.7 | `xfetch` | 46.56 | 46.84 | 50.81 | 11.6 | 10.24 MB |
| fastfetch | 2.73.1 | `fastfetch --logo none` | 48.58 | 49.31 | 55.62 | 11.4 | 2.15 MB |
| neofetch-win | 1.3.1 | `neofetch` | 59.61 | 64.41 | 106.88 | 7.7 | 0.06 MB |
| horizonfetch | 0.35-2 | `horizonfetch` | 81.53 | 81.07 | 90.28 | 13.3 | 0.50 MB |
| wretch | 1.4.1 | `wretch` | 696.76 | 718.45 | 808.71 | 15.4 | 0.95 MB |
| BinaryFetch | 1.8 | `BinaryFetch` | 1008.99 | 1006.77 | 1106.66 | 21.2 | 1.68 MB |
| starfetch | 0.2.4 | `starfetch` | 3828.83 | 3840.65 | 4021.04 | 21.0 | 0.85 MB |
| fullfetch | 3.2.2 | `fullfetch` | 4104.50 | 4111.35 | 4269.21 | 19.5 | 10.76 MB |

## Footprint

| Artifact | Release size | Crates / packages |
| --- | ---: | --- |
| xfetch core 1.0.7 | 10,739,712 B (10.24 MB / 10.24 MiB) | 162 unique crates (cargo tree); 219 Cargo.lock packages |
| fastfetch 2.73.1 | 2,252,600 B (2.15 MB / 2.15 MiB) | winget binary |

*JSON workloads: 30 runs with 3 warm-ups (fastfetch `--logo none`). Tool table: 10 runs with 2 warm-ups; flags shown above; module sets and logos differ between tools. `--no-cache` default JSON: 1380.80 ms (cold package probe).*

*Windows notes: default runs use the 300 s package cache primed before the run; `--no-cache` (or an expired cache) runs `winget list --source winget` and Scoop detection (filesystem count, `scoop list` fallback). All comparison tools were installed with winget (`Fastfetch-cli.Fastfetch`, `nepnep.neofetch-win`, `Horizon.Horizonfetch`, `Buct0r.fullfetch`, `Linus-Shyu.StarFetch`, `BinaryFetch-CLI.BinaryFetch`, `TheSillyBoi.Wretch`, `myselfrxvi.sysfetchme`); macchina, pfetch-rs, nerdfetch and hyfetch are not available in winget. Default human output uses the built-in fallback logo for xfetch and `--logo none` for fastfetch. The xfetch numbers include the Windows backend optimizations in `rscluster/sinf` (`update/optimization`), pinned through the `sinf` entry in `Cargo.lock`.*
