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
