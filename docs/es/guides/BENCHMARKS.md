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
| `--version` | 39.78 | 32.90 | 1.21x | 11.5 | 9.9 |
| JSON mínimo (OS + kernel) | 41.51 | 36.92 | 1.12x | 11.5 | 10.2 |
| JSON ligero (12 módulos) | 44.87 | 43.55 | 1.03x | 11.5 | 11.0 |
| Solo paquetes JSON | 42.80 | 34.80 | 1.23x | 11.5 | 10.1 |
| JSON hardware (10 módulos) | 64.52 | 41.55 | 1.55x | 13.0 | 10.9 |
| JSON común (16 módulos) | 46.65 | 47.81 | 0.98x | 11.5 | 11.5 |
| JSON por defecto | 45.90 | 48.04 | 0.96x | 11.6 | 11.4 |
| Salida humana por defecto | 45.85 | 47.05 | 0.97x | 11.5 | 11.4 |
| `--help` | 37.33 | 40.12 | 0.93x | 11.6 | 10.0 |
| Salida humana mínima | 42.36 | 36.13 | 1.17x | 11.6 | 10.2 |

## Latencia por sonda (mediana, un módulo por proceso)

| Sonda | xfetch | fastfetch | Sonda | xfetch | fastfetch |
| --- | ---: | ---: | --- | ---: | ---: |
| `os` | 41.58 | 38.43 | `packages` | 40.28 | 33.97 |
| `kernel` | 40.65 | 33.81 | `uptime` | 43.13 | 35.55 |
| `host` | 41.34 | 32.96 | `datetime` | 41.25 | 34.95 |
| `cpu` | 42.11 | 33.80 | `local_ip` | 44.97 | 35.19 |
| `gpu` | 41.65 | 36.14 | `shell` | 41.72 | 33.18 |
| `memory` | 41.90 | 33.57 | `terminal` | 40.80 | 34.52 |
| `swap` | 41.61 | 34.10 | `wm` | 40.58 | 34.94 |
| `disk` | 45.08 | 36.05 | `battery` | 42.61 | 33.84 |

## Todas las herramientas fetch (salida humana por defecto)

| Herramienta | Versión | Comando / flags | Mediana | Media | p95 | RSS | Instalado |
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

## Huella

| Artefacto | Tamaño release | Crates / paquetes |
| --- | ---: | --- |
| xfetch core 1.0.7 | 10,757,632 B (10.26 MB / 10.26 MiB) | 162 crates únicos (cargo tree); 219 paquetes en Cargo.lock |
| fastfetch 2.73.1 | 2,252,600 B (2.15 MB / 2.15 MiB) | Binario de winget |

*Cargas JSON: 30 ejecuciones con 3 calentamientos (fastfetch `--logo none`). Tabla de herramientas: 10 ejecuciones con 2 calentamientos; flags mostrados; conjuntos de módulos y logos varían entre herramientas. JSON por defecto con `--no-cache`: 1329.72 ms (sonda de paquetes en frío).*

*Notas de Windows: las ejecuciones por defecto usan la caché de paquetes de 300 s preparada antes de la tanda; `--no-cache` (o una caché caducada) ejecuta `winget list --source winget` y la detección de Scoop (conteo en el sistema de archivos, con `scoop list` como alternativa). Todas las herramientas de comparación se instalaron con winget (`Fastfetch-cli.Fastfetch`, `nepnep.neofetch-win`, `Horizon.Horizonfetch`, `Buct0r.fullfetch`, `Linus-Shyu.StarFetch`, `BinaryFetch-CLI.BinaryFetch`, `TheSillyBoi.Wretch`, `myselfrxvi.sysfetchme`); macchina, pfetch-rs, nerdfetch e hyfetch no están disponibles en winget. La salida humana por defecto usa el logo de reserva integrado para xfetch y `--logo none` para fastfetch. Las cifras de xfetch incluyen las optimizaciones del backend Windows de `rscluster/sinf` (`update/optimization`), fijadas mediante la entrada de `sinf` en `Cargo.lock`.*

# Benchmarks — X Linux (rolling), x86_64

*X Linux (rolling) · Intel Core i7-14650HX (24 hilos) · 93.89 GiB · 2026-12-26. Tiempos en ms, RSS en MiB; medianas. Cargas JSON: 30 ejecuciones con 3 calentamientos (fastfetch `--logo none`). Configuración `HOME`/XDG aislada, caché de paquetes caliente (véase la nota).*

Reproducir con `bash scripts/bench-linux.sh` (necesita un compilador de C para el arnés de tiempos/RSS y fastfetch). Conjuntos de módulos en Linux: Mínimo `os,kernel`; Ligero `os,kernel,hostname,uptime,packages,shell,terminal,cpu,gpu,memory,disk,battery`; Paquetes `packages`; Hardware `cpu,gpu,memory,swap,disk,battery,cpu:caches,memory:hardware,disk:devices,displays`; Común `os,kernel,hostname,uptime,packages,shell,terminal,cpu,gpu,memory,swap,disk,battery,local_ip,datetime,user`; Por defecto = valores integrados con `HOME`/XDG aislados (sin configuración de usuario).

## xfetch vs fastfetch

| Carga | xfetch | fastfetch | Ratio (xfetch/fastfetch) | RSS xfetch | RSS fastfetch |
| --- | ---: | ---: | ---: | ---: | ---: |
| `--version` | 2.17 | 2.02 | 1.07x | 4.4 | 3.3 |
| JSON mínimo (OS + kernel) | 4.46 | 2.19 | 2.04x | 8.8 | 3.7 |
| JSON ligero (12 módulos) | 8.74 | 6.64 | 1.32x | 10.0 | 4.4 |
| Solo paquetes JSON | 4.27 | 2.34 | 1.83x | 8.9 | 3.9 |
| JSON hardware (10 módulos) | 18.92 | 15.23 | 1.24x | 9.9 | 4.3 |
| JSON común (16 módulos) | 9.16 | 7.03 | 1.30x | 9.9 | 4.5 |
| JSON por defecto | 8.54 | 22.02 | **0.39x (2.6x faster)** | 10.0 | 9.2 |
| Salida humana por defecto | 9.18 | 18.78 | **0.49x (2.0x faster)** | 10.0 | 9.2 |
| `--help` | 3.81 | 2.17 | 1.75x | 6.3 | 3.5 |
| Salida humana mínima | 4.39 | 2.15 | 2.04x | 9.0 | 3.8 |

## Latencia por sonda (mediana, un módulo por proceso)

| Sonda | xfetch | fastfetch | Sonda | xfetch | fastfetch |
| --- | ---: | ---: | --- | ---: | ---: |
| `os` | 4.26 | 2.17 | `packages` | 4.32 | 2.38 |
| `kernel` | 4.46 | 2.17 | `uptime` | 4.91 | 2.23 |
| `hostname` | 4.45 | 2.29 | `datetime` | 4.83 | 2.13 |
| `cpu` | 6.26 | 4.58 | `local_ip` | 4.88 | 2.52 |
| `gpu` | 8.80 | 2.69 | `shell` | 4.30 | 2.60 |
| `memory` | 6.19 | 2.28 | `terminal` | 4.45 | 2.31 |
| `swap` | 5.96 | 2.48 | `wm` | 4.57 | 7.28 |
| `disk` | 4.94 | 2.58 | `battery` | 4.95 | 2.99 |

## Todas las herramientas fetch (salida humana por defecto)

| Herramienta | Versión | Comando / flags | Mediana | Media | p95 | RSS | Instalado |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| pfetch-rs | 3.1.1 | `pfetch --no-color` | 3.63 | 3.57 | 4.04 | 4.4 | 2.00 MB |
| xfetch | 1.0.7 | `xfetch` | 8.60 | 8.62 | 9.58 | 10.1 | 14.26 MB |
| fastfetch | 2.72.0 | `fastfetch --logo none` | 32.42 | 44.80 | 96.39 | 9.1 | 1.92 MB |
| uwufetch | 2.1 | `uwufetch` | 48.45 | 50.17 | 77.03 | 13.4 | 0.03 MB |
| macchina | 6.4.0 | `macchina` | 51.69 | 52.13 | 57.73 | 15.3 | 2.98 MB |
| hyfetch | 2.1.1 | `hyfetch -C <config> -p rainbow -m 8bit -b fastfetch` | 128.14 | 129.63 | 145.51 | 9.2 | 3.52 MB |
| screenfetch | 3.9.9 | `screenfetch -n -N` | 1537.90 | 1551.86 | 1741.16 | 29.8 | 0.25 MB |

## Huella

| Artefacto | Tamaño release | Crates / paquetes |
| --- | ---: | --- |
| xfetch core 1.0.7 | 14952880 B (14.26 MB / 14.26 MiB) | 140 unique crates (cargo tree); 219 Cargo.lock packages |
| fastfetch 2.72.0 | 2009176 B (1.92 MB / 1.92 MiB) | Binario del sistema |

*Cargas JSON: 30 ejecuciones con 3 calentamientos (fastfetch `--logo none`). Tabla de herramientas: 10 ejecuciones con 2 calentamientos; flags mostrados; conjuntos de módulos y logos varían entre herramientas. JSON por defecto con `--no-cache`: 11.58 ms (sonda de paquetes en frío).*

*Notas de Linux: el arnés aísla `HOME`, `XDG_CONFIG_HOME`, `XDG_CACHE_HOME`, `XDG_DATA_HOME` y `XDG_STATE_HOME` y prepara la caché de paquetes de 300 s antes de las tandas. Las mediciones se hicieron en el host X Linux compartido con carga de fondo de escritorio/QEMU; compárense las ratios más que los milisegundos absolutos entre máquinas. `fastfetch` está instalado; `pfetch-rs`, `macchina`, `screenfetch`, `hyfetch` y `uwufetch` se ejecutaron desde paquetes Arch extraídos localmente en un sandbox temporal (sin instalación en el sistema, `hyfetch` con configuración mínima y backend `fastfetch`, `uwufetch` con su librería/datos extraídos); `neofetch`, `nerdfetch` y `pfetch` no están en los repositorios oficiales. La salida humana por defecto usa el logo de reserva integrado para xfetch y `--logo none` para fastfetch. El JSON hardware usa la ruta selectiva `sinf::hardware::HardwareRefreshKind` para los módulos de inventario opt-in. Las cifras de xfetch incluyen las optimizaciones Linux de GPU, direcciones locales, paquetes, tamaño de terminal de la UI y arranque de CLI mediante las APIs aditivas de `sinf` y los módulos de borde de `split/wasm-refact`.*
