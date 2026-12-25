# Benchmarks — macOS 27.3 (26C62), Apple M4

[English](../../en/guides/BENCHMARKS.md)

*macOS 27.3 (26C62) · Apple M4 (10 núcleos) · 16 GiB · 2026-12-25. Tiempos en ms, RSS en MiB; medianas. Cargas JSON: 30 ejecuciones con 3 calentamientos (fastfetch `--logo none`).*

## xfetch vs fastfetch

| Carga | xfetch | fastfetch | Ratio (xfetch/fastfetch) | RSS xfetch | RSS fastfetch |
| --- | ---: | ---: | ---: | ---: | ---: |
| `--version` | 4.43 | 4.56 | 0.97x | 8.8 | 4.4 |
| JSON mínimo (OS + kernel) | 4.43 | 4.49 | 0.99x | 9.8 | 4.9 |
| JSON ligero (12 módulos) | 5.19 | 35.03 | **0.15x (6.7x más rápido)** | 10.1 | 8.7 |
| Solo paquetes JSON | 4.62 | 4.59 | 1.01x | 9.9 | 4.7 |
| JSON hardware (10 módulos) | 7.38 | 16.07 | **0.46x (2.2x más rápido)** | 11.8 | 32.3 |
| JSON común (16 módulos) | 7.67 | 45.55 | **0.17x (5.9x más rápido)** | 12.1 | 33.8 |
| JSON por defecto | 7.49 | 44.65 | **0.17x (6.0x más rápido)** | 11.9 | 34.3 |
| Salida humana por defecto | 12.48 | 45.83 | **0.27x (3.7x más rápido)** | 12.1 | 34.1 |
| `--help` | 4.53 | 4.39 | 1.03x | 8.9 | 4.5 |
| Salida humana mínima | 9.53 | 4.55 | 2.09x | 10.0 | 4.8 |

## Latencia por sonda (mediana, un módulo por proceso)

| Sonda | xfetch | fastfetch | Sonda | xfetch | fastfetch |
| --- | ---: | ---: | --- | ---: | ---: |
| `os` | 4.66 | 4.58 | `packages` | 4.83 | 4.57 |
| `kernel` | 4.47 | 4.76 | `uptime` | 4.58 | 4.74 |
| `host` | 4.76 | 4.35 | `datetime` | 4.60 | 4.60 |
| `cpu` | 4.77 | 4.58 | `local_ip` | 5.08 | 4.55 |
| `gpu` | 4.91 | 15.53 | `shell` | 4.59 | 4.42 |
| `memory` | 4.78 | 4.73 | `terminal` | 4.48 | 4.18 |
| `swap` | 4.53 | 4.38 | `wm` | 4.41 | 34.25 |
| `disk` | 6.78 | 4.74 | `battery` | 4.82 | 5.12 |

## Todas las herramientas fetch (salida humana por defecto)

| Herramienta | Versión | Comando / flags | Mediana | Media | p95 | RSS | Instalado |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| pfetch-rs | 3.1.1 | `pfetch --no-color` | 3.47 | 3.47 | 3.62 | 4.3 | 1.5 MB |
| xfetch | 1.0.7 | `xfetch` | 12.75 | 12.72 | 13.22 | 12.2 | 11.3 MB |
| nerdfetch | 8.5.5 | `nerdfetch` | 36.03 | 36.58 | 36.28 | 2.2 | 32 KB |
| macchina | 6.4.0 | `macchina` | 36.26 | 37.01 | 40.16 | 8.7 | 1.7 MB |
| fastfetch | 2.68.1 | `fastfetch --logo none` | 46.16 | 48.25 | 50.78 | 34.1 | 1.8 MB |
| screenfetch | 3.9.9 | `screenfetch -n -N` | 527.19 | 534.38 | 551.38 | 31.9 | 344 KB |
| hyfetch | 2.1.1 | `hyfetch -C <config>` (backend neofetch) | 5610.95 | 5590.78 | 5660.61 | 59.9 | 12 MB |

## Huella

| Artefacto | Tamaño release | Crates / paquetes |
| --- | ---: | --- |
| xfetch core 1.0.7 | 11,322,576 B (11.32 MB / 10.80 MiB) | 152 crates únicos; 219 paquetes en Cargo.lock |
| fastfetch 2.68.1 | 1,405,520 B (1.41 MB / 1.34 MiB) | Binario de Homebrew |

*Tabla de herramientas: 10 ejecuciones con 2 calentamientos; flags mostrados; conjuntos de módulos y logos varían entre herramientas. JSON por defecto con `--no-cache`: 23.47 ms. Neofetch no instalado.*

# Benchmarks — Windows 11 Pro (26300), x86_64 (VM QEMU)

*Windows 11 Pro (26300) · Intel Core i7-14650HX (8 núcleos / 16 hilos) · 32 GiB · VM QEMU · 2026-12-25. Tiempos en ms, RSS en MiB (working set máximo); medianas. Cargas JSON: 30 ejecuciones con 3 calentamientos (fastfetch `--logo none`). Caché de paquetes caliente (véase la nota).*

Reproducir con `powershell -File scripts/bench-windows.ps1` (o `pwsh`). Conjuntos de módulos en Windows: Mínimo `os,kernel`; Ligero `os,kernel,hostname,uptime,packages,shell,terminal,cpu,gpu,memory,disk,battery`; Paquetes `packages`; Hardware `cpu,gpu,memory,swap,disk,battery,cpu:caches,memory:hardware,disk:devices,displays`; Común `os,kernel,hostname,uptime,packages,shell,terminal,cpu,gpu,memory,swap,disk,battery,local_ip,datetime,user`; Por defecto = valores integrados con `XDG_CONFIG_HOME` aislado (sin configuración de usuario).

## xfetch vs fastfetch

| Carga | xfetch | fastfetch | Ratio (xfetch/fastfetch) | RSS xfetch | RSS fastfetch |
| --- | ---: | ---: | ---: | ---: | ---: |
| `--version` | 40.74 | 36.43 | 1.12x | 11.5 | 9.9 |
| JSON mínimo (OS + kernel) | 40.87 | 36.78 | 1.11x | 11.6 | 10.2 |
| JSON ligero (12 módulos) | 45.34 | 43.70 | 1.04x | 11.6 | 11.0 |
| Solo paquetes JSON | 41.10 | 35.23 | 1.17x | 11.5 | 10.1 |
| JSON hardware (10 módulos) | 66.11 | 42.41 | 1.56x | 13.0 | 10.9 |
| JSON común (16 módulos) | 52.44 | 47.26 | 1.11x | 12.4 | 11.5 |
| JSON por defecto | 46.27 | 48.13 | 0.96x | 11.5 | 11.4 |
| Salida humana por defecto | 45.83 | 47.09 | 0.97x | 11.5 | 11.4 |
| `--help` | 36.93 | 39.66 | 0.93x | 11.6 | 10.0 |
| Salida humana mínima | 42.62 | 36.95 | 1.15x | 11.6 | 10.2 |

## Latencia por sonda (mediana, un módulo por proceso)

| Sonda | xfetch | fastfetch | Sonda | xfetch | fastfetch |
| --- | ---: | ---: | --- | ---: | ---: |
| `os` | 40.95 | 36.63 | `packages` | 41.07 | 36.25 |
| `kernel` | 40.81 | 33.77 | `uptime` | 41.46 | 36.68 |
| `host` | 41.33 | 34.56 | `datetime` | 42.45 | 36.26 |
| `cpu` | 41.03 | 34.28 | `local_ip` | 52.86 | 35.90 |
| `gpu` | 41.88 | 35.47 | `shell` | 41.86 | 34.85 |
| `memory` | 43.29 | 34.97 | `terminal` | 41.62 | 36.34 |
| `swap` | 44.13 | 34.92 | `wm` | 41.69 | 35.46 |
| `disk` | 44.96 | 38.40 | `battery` | 42.13 | 34.81 |

## Todas las herramientas fetch (salida humana por defecto)

| Herramienta | Versión | Comando / flags | Mediana | Media | p95 | RSS | Instalado |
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

## Huella

| Artefacto | Tamaño release | Crates / paquetes |
| --- | ---: | --- |
| xfetch core 1.0.7 | 10,739,712 B (10.24 MB / 10.24 MiB) | 162 crates únicos (cargo tree); 219 paquetes en Cargo.lock |
| fastfetch 2.73.1 | 2,252,600 B (2.15 MB / 2.15 MiB) | Binario de winget |

*Cargas JSON: 30 ejecuciones con 3 calentamientos (fastfetch `--logo none`). Tabla de herramientas: 10 ejecuciones con 2 calentamientos; flags mostrados; conjuntos de módulos y logos varían entre herramientas. JSON por defecto con `--no-cache`: 1380.80 ms (sonda de paquetes en frío).*

*Notas de Windows: las ejecuciones por defecto usan la caché de paquetes de 300 s preparada antes de la tanda; `--no-cache` (o una caché caducada) ejecuta `winget list --source winget` y la detección de Scoop (conteo en el sistema de archivos, con `scoop list` como alternativa). Todas las herramientas de comparación se instalaron con winget (`Fastfetch-cli.Fastfetch`, `nepnep.neofetch-win`, `Horizon.Horizonfetch`, `Buct0r.fullfetch`, `Linus-Shyu.StarFetch`, `BinaryFetch-CLI.BinaryFetch`, `TheSillyBoi.Wretch`, `myselfrxvi.sysfetchme`); macchina, pfetch-rs, nerdfetch e hyfetch no están disponibles en winget. La salida humana por defecto usa el logo de reserva integrado para xfetch y `--logo none` para fastfetch. Las cifras de xfetch incluyen las optimizaciones del backend Windows de `rscluster/sinf` (`update/optimization`), fijadas mediante la entrada de `sinf` en `Cargo.lock`.*
